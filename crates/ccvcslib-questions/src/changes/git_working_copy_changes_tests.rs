// codechi:test zut
use super::git_working_copy_changes;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, WorkingCopyChanges};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn working_copy_changes_requests_and_answers() {
    for (reply, expected) in [
        (GitReply::Ok(b"1 .M N... 1 1 1 a b x\0? y\0u UU N... 1 1 1 1 a b c z\0".to_vec()),
            Ok(WorkingCopyChanges { changed: vec!["x".into()], untracked: vec!["y".into()], conflicted: vec!["z".into()] })),
        (GitReply::Ok(vec![]), Ok(WorkingCopyChanges::default())),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_working_copy_changes(&run, Hook, Path::new("repo")), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "-z", "--untracked-files=all", "--no-renames"]], GitLimit::Bounded);
    }
}
