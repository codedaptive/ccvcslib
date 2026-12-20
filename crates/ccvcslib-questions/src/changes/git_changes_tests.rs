// codechi:test zut
use super::git_changes;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{ChangeKind, ChangedPath, Changes, ChangesSince, GitEnvPolicy::Hook, Revision, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn changes_resolves_parent_before_status_and_optional_patch() {
    for name in ["HEAD", "--all"] {
        let run = script(vec![]);
        assert_eq!(git_changes(&run, Hook, Path::new("repo"), &ChangesSince::Revision(Revision(name.into()))),
            Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    let parent = &["-c", "diff.autoRefreshIndex=false", "-c", "core.quotePath=false", "rev-parse", "--verify",
        "--quiet", "HEAD~1^{commit}"][..];
    let status = &["-c", "core.quotePath=false", "diff", "--name-status", "--find-renames", "--relative", "-z",
        "HEAD~1...HEAD", "--"][..];
    let patch = &["-c", "core.quotePath=false", "diff", "--unified=0", "--inter-hunk-context=0", "--no-color",
        "--no-ext-diff", "--no-textconv", "--find-renames", "--relative", "--src-prefix=a/", "--dst-prefix=b/",
        "HEAD~1...HEAD", "--"][..];
    let absent = GitReply::Exit { status: Some(1), stderr: String::new(), args: vec![], signal: None };
    let found = || GitReply::Ok(b"abcd\n".to_vec());
    let added = || GitReply::Ok(b"A\0x\0".to_vec());
    let paths = || vec![ChangedPath { path: "x".into(), kind: ChangeKind::Added }];
    for (replies, args, expected) in [
        (vec![absent], vec![parent], Ok(None)),
        (vec![outside()], vec![parent], Err(VcsError::NotAWorkingCopy)),
        (vec![found(), outside()], vec![parent, status], Err(VcsError::NotAWorkingCopy)),
        (vec![found(), GitReply::Ok(vec![])], vec![parent, status],
            Ok(Some(Changes { paths: vec![], patch: Some(String::new()) }))),
        (vec![found(), added(), outside()], vec![parent, status, patch],
            Ok(Some(Changes { paths: paths(), patch: None }))),
        (vec![found(), added(), GitReply::Ok(b"+++ b/x\n".to_vec())], vec![parent, status, patch],
            Ok(Some(Changes { paths: paths(), patch: Some("+++ b/x\n".into()) }))),
    ] {
        let run = script(replies);
        assert_eq!(git_changes(&run, Hook, Path::new("repo"), &ChangesSince::LastRevision), expected);
        check(&run, &args, GitLimit::Bounded);
    }
}
