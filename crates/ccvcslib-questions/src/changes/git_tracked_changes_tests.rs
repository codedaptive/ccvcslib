// codechi:test zut
use super::git_tracked_changes;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn tracked_changes_requests_and_answers() {
    for (reply, expected) in [
        (GitReply::Ok(vec![]), Ok(false)),
        (GitReply::Ok(b" M x\0".to_vec()), Ok(true)),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_tracked_changes(&run, Hook, Path::new("repo")), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "status", "--porcelain", "-z", "--untracked-files=no", "--", "."]], GitLimit::Bounded);
    }
}
