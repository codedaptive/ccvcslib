// codechi:test zut
use super::git_tracked_entries;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, TrackedEntry, RevisionEntryKind, WorkTreeState};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn tracked_entries_requests_and_answers() {
    for (reply, expected) in [
        (GitReply::Ok(b"S 120000 abcd 0\tx\0".to_vec()), Ok(vec![TrackedEntry {
            path: "x".into(), kind: RevisionEntryKind::Link, state: WorkTreeState::LeftOut,
        }])),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_tracked_entries(&run, Hook, Path::new("repo")), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t", "--cached", "--deleted", "--full-name", "--", ":/"]], GitLimit::Bounded);
    }
}
