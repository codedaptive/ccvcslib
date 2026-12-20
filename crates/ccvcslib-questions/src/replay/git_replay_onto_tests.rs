// codechi:test zut
use super::git_replay_onto::replay_with_usage;
use ccvcslib_data::{Expected, RefMove, ReplayUsage};
use crate::git_replay_onto;
use ccvcslib_data::{GitEnvPolicy, ReplayOutcome, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitScripted, ScriptedGitRun, scripted_output};
use std::path::Path;

#[test]
fn git_replay_onto_requests_and_answers() {
    let dir = Path::new("repo");
    let run = ScriptedGitRun::new(vec![]);
    let (id, short) = (Revision("1".repeat(40)), Revision("abc".into()));
    for (base, tip_ref, onto, attributes_from, message) in [
        (&short, "refs/heads/topic", &id, &id, "not a revision id"),
        (&id, "refs/heads/topic", &short, &id, "not a revision id"),
        (&id, "refs/heads/topic", &id, &short, "not a revision id"),
        (&id, "heads/topic", &id, &id, "not a full ref name"),
        (&id, "-x", &id, &id, "not a full ref name"),
        (&id, "refs/heads/a\nb", &id, &id, "ref name holds a NUL or line break: \"refs/heads/a\\nb\""),
        (&id, "refs/heads/a\rb", &id, &id, "ref name holds a NUL or line break: \"refs/heads/a\\rb\""),
        (&id, "refs/heads/a\0b", &id, &id, "ref name holds a NUL or line break: \"refs/heads/a\\0b\""),
    ] {
        assert_eq!(
            git_replay_onto(&run, GitEnvPolicy::Lifecycle, dir, base, tip_ref, onto, attributes_from),
            Err(VcsError::Failed(VcsFailure::new(message, None))),
            "{base:?} {tip_ref:?} {onto:?} {attributes_from:?}"
        );
    }
    assert!(run.asked().is_empty());
    let onto = Revision("2".repeat(40));
    let attr = Revision("3".repeat(40));
    let replay = |run: &ScriptedGitRun, usage| {
        replay_with_usage(run, GitEnvPolicy::Hook, dir, [&id, &onto, &attr], "refs/heads/topic", usage)
    };
    assert_eq!(replay(&run, ReplayUsage::Missing), Err(VcsError::Failed("this git has no replay command".into())));
    assert!(run.asked().is_empty());
    let action = [format!("--attr-source={}", "3".repeat(40)), "replay".into(), "--ref-action=print".into(),
        "--onto".into(), "2".repeat(40), "--end-of-options".into(), format!("{}..refs/heads/topic", "1".repeat(40))];
    let legacy = [&action[..2], &action[3..]].concat();
    let fail = |message, code| {
        let mut failure = VcsFailure::new(message, code);
        failure.args = action.to_vec();
        Err(VcsError::Failed(failure))
    };
    let update = format!("update refs/heads/topic {} {}\n", "4".repeat(40), "5".repeat(40));
    let moved = RefMove { name: "refs/heads/topic".into(), expected: Expected::At(Revision("5".repeat(40))),
        new: Some(Revision("4".repeat(40))) };
    for (ref_action, output, expected) in [
        (true, Ok(scripted_output(0, update.as_bytes(), b"")), Ok(ReplayOutcome::Moves(vec![moved]))),
        (false, Ok(scripted_output(0, b"", b"")), Ok(ReplayOutcome::Moves(vec![]))),
        (true, Ok(scripted_output(1, b"", b"")), Ok(ReplayOutcome::Conflicted)),
        (true, Ok(scripted_output(1, b"a", b"b")), fail("a\nb", Some(1))),
        (true, Ok(scripted_output(128, b"", b"denied")), fail("denied", Some(128))),
        (true, Ok(scripted_output(0, b"x", b"")), fail("replay answer lacks its final line feed: \"x\"", None)),
        (true, Ok(scripted_output(0, b"x\n", b"")), fail("replay answered a line that is not a ref update: \"x\"", None)),
        (true, Ok(scripted_output(0, b"update r a b\n", b"")),
            fail("replay answered a line that is not a ref update: \"update r a b\"", None)),
        (true, Ok(scripted_output(0, b"\xff", b"")), fail("replay answered text that is not UTF-8: \"�\"", None)),
        (true, Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
        (true, Err(VcsError::Failed("start".into())), Err(VcsError::Failed("start".into()))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Output(output)]);
        assert_eq!(replay(&run, ReplayUsage::Present { ref_action }), expected);
        let [GitAsked::Output(req)] = &run.asked()[..] else { panic!("expected one replay") };
        let args = if ref_action { &action[..] } else { &legacy[..] };
        assert_eq!(req.limit, GitLimit::Unlimited);
        assert_eq!(req.args, args.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, GitEnvPolicy::Hook);
        assert_eq!(req.stdin, None);
        assert!(req.control.is_none());
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ]);
    }
}
