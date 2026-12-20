// codechi:test zut
//! Unit tests of `read_replay` over replay exits and outputs written as literals.

use super::read_replay::read_replay;
use ccvcslib_data::{Expected, RefMove, ReplayOutcome, Revision, VcsError, VcsFailure};

#[test]
fn read_replay_reads_each_exit() {
    let (a, b, c, d) = ("a".repeat(40), "b".repeat(40), "c".repeat(40), "d".repeat(40));
    let one = format!("update refs/heads/topic {a} {b}\n");
    let two = format!("update refs/heads/one {a} {b}\nupdate refs/heads/two {c} {d}\n");
    let unended = format!("update refs/heads/topic {a} {b}");
    let short = format!("update refs/heads/topic abc {b}\n");
    let moved = |name: &str, new: &str, old: &str| RefMove {
        name: name.into(),
        expected: Expected::At(Revision(old.into())),
        new: Some(Revision(new.into())),
    };
    let failed = |message: String, exit_status| Err(VcsError::Failed(VcsFailure::new(message, exit_status)));
    for (status, stdout, stderr, expected) in [
        (Some(0), one.as_str(), "", Ok(ReplayOutcome::Moves(vec![moved("refs/heads/topic", &a, &b)]))),
        (
            Some(0),
            two.as_str(),
            "",
            Ok(ReplayOutcome::Moves(vec![moved("refs/heads/one", &a, &b), moved("refs/heads/two", &c, &d)])),
        ),
        (Some(0), "", "", Ok(ReplayOutcome::Moves(vec![]))),
        (Some(1), "", "", Ok(ReplayOutcome::Conflicted)),
        (Some(1), "", "error: something broke\n", failed("error: something broke".into(), Some(1))),
        (Some(0), "pick refs/heads/topic\n", "", failed("replay answered a line that is not a ref update: \"pick refs/heads/topic\"".into(), None)),
        (Some(0), unended.as_str(), "", failed(format!("replay answer lacks its final line feed: \"update refs/heads/topic {a} {b}\""), None)),
        (Some(0), short.as_str(), "", failed(format!("replay answered a line that is not a ref update: \"update refs/heads/topic abc {b}\""), None)),
    ] {
        assert_eq!(read_replay(status, stdout.as_bytes(), stderr.as_bytes()), expected, "{status:?} {stdout:?}");
    }
}
