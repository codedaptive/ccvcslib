// codechi:test zut
use super::git_dirty_paths;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn dirty_paths_requests_and_answers() {
    let prefix = &["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-prefix"][..];
    let status = &["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "-z", "--untracked-files=all", "--", "."][..];
    for (replies, args, expected) in [
        (vec![outside()], vec![prefix], Err(VcsError::NotAWorkingCopy)),
        (vec![GitReply::Ok(vec![]), outside()], vec![prefix, status], Err(VcsError::NotAWorkingCopy)),
        (vec![GitReply::Ok(b"sub/\n".to_vec()), GitReply::Ok(b"? sub/a\0? b\0".to_vec())],
            vec![prefix, status], Ok(vec!["a".into()])),
    ] {
        let run = script(replies);
        assert_eq!(git_dirty_paths(&run, Hook, Path::new("repo")), expected);
        check(&run, &args, GitLimit::Bounded);
    }
}
