// codechi:test zut
use super::git_uncommitted_diff_as_stored;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn git_uncommitted_diff_as_stored_mode_and_bytes() {
    for (reply, expected) in [
        (GitReply::Ok(b"\xff\0\n".to_vec()), Ok(vec![255, 0, 10])),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![GitReply::Ok(b"abcd\n".to_vec()), reply]);
        assert_eq!(git_uncommitted_diff_as_stored(&run, Hook, Path::new("repo")), expected);
        check(&run, &[
            &["-c", "diff.autoRefreshIndex=false", "rev-parse", "-q", "--verify", "HEAD^{commit}"],
            &["-c", "diff.autoRefreshIndex=false", "-c", "core.quotepath=off", "-c",
                "diff.suppressBlankEmpty=false", "diff", "--binary", "--no-color", "--no-ext-diff", "--no-textconv",
                "--no-renames", "--diff-algorithm=myers", "--unified=3", "--inter-hunk-context=0", "--no-indent-heuristic",
                "--src-prefix=a/", "--dst-prefix=b/", "abcd"],
        ], GitLimit::Bounded);
    }
}
