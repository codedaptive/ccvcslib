// codechi:test zut
use super::git_untracked_entries;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn untracked_entries_requests_and_answers() {
    for (reply, expected) in [
        (GitReply::Ok(b"a b\0c\0".to_vec()), Ok(vec!["a b".into(), "c".into()])),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_untracked_entries(&run, Hook, Path::new("repo")), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-o", "--exclude-standard"]], GitLimit::Unlimited);
    }
}
