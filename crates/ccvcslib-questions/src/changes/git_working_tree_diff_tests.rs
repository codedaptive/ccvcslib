// codechi:test zut
use super::git_working_tree_diff;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, Revision};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn working_tree_diff_requests_and_answers() {
    for base in ["HEAD", "-x", "", "abc", "main..HEAD"] {
        let run = script(vec![]);
        assert_eq!(git_working_tree_diff(&run, Hook, Path::new("repo"), &Revision(base.into())),
            Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    for (reply, expected) in [
        (GitReply::Ok(b"\xff\0".to_vec()), Ok(vec![255, 0])),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_working_tree_diff(&run, Hook, Path::new("repo"), &Revision("abcd".into())), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "diff", "--no-ext-diff", "--binary", "abcd", "--"]], GitLimit::Unlimited);
    }
}
