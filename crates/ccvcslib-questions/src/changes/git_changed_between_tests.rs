// codechi:test zut
use super::git_changed_between;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, Revision, ChangedPath, ChangeKind};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn changed_between_requests_and_answers() {
    for (from, to) in [("HEAD", "1234"), ("abcd", "-x"), ("--all", "abcd"), ("abcd", "HEAD")] {
        let run = script(vec![]);
        assert_eq!(git_changed_between(&run, Hook, Path::new("repo"), &Revision(from.into()), &Revision(to.into())),
            Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    for (reply, expected) in [
        (GitReply::Ok(b"D\0old\0A\0new\0".to_vec()), Ok(vec![
            ChangedPath { path: "old".into(), kind: ChangeKind::Deleted },
            ChangedPath { path: "new".into(), kind: ChangeKind::Added },
        ])),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_changed_between(&run, Hook, Path::new("repo"), &Revision("abcd".into()), &Revision("1234".into())), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "diff", "--name-status", "-z", "--no-renames", "abcd", "1234", "--"]], GitLimit::Bounded);
    }
}
