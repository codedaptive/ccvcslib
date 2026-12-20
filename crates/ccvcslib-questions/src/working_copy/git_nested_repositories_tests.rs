// codechi:test zut
use super::git_nested_repositories;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitAsked, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn nested_repositories_keeps_only_gitlinks_in_listing_order() {
    let records = b"S 160000 abcd 0\tz\0H 100644 abcd 0\tf\0H 160000 abcd 0\ta\0";
    for (replies, expected) in [
        (vec![GitReply::Ok(records.to_vec())], Ok(vec!["z".into(), "a".into()])),
        (vec![GitReply::Unavailable, GitReply::NotAWorkingCopy], Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        assert_eq!(git_nested_repositories(&run, Hook, Path::new("repo")), expected);
        let GitAsked::Reply(req) = &run.asked()[0] else { panic!("expected reply") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t", "--recurse-submodules"]);
    }
}
