// codechi:test zut
use super::git_nested_repositories;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::path::Path;
#[cfg(unix)]
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

#[test]
fn nested_repositories_keeps_only_gitlinks_in_listing_order() {
    let records = b"S 160000 abcd 0\tz\0H 100644 abcd 0\tf\0H 160000 abcd 0\ta\0";
    let recursive = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t", "--recurse-submodules"][..];
    let plain = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t"][..];
    let files = ScriptedGitFiles::new(vec![], None);
    for (replies, args, expected) in [
        (vec![GitReply::Ok(records.to_vec()); 2], vec![recursive, plain], Ok(vec!["z".into(), "a".into()])),
        #[cfg(unix)]
        (vec![GitReply::Ok(b"H 160000 abcd 0\tsub\xe9\0".to_vec()); 2], vec![recursive, plain],
            Ok(vec![OsStr::from_bytes(b"sub\xe9").into()])),
        (vec![GitReply::Ok(records.to_vec()), GitReply::NotAWorkingCopy], vec![recursive, plain], Err(VcsError::NotAWorkingCopy)),
        (vec![GitReply::Unavailable, GitReply::NotAWorkingCopy], vec![recursive], Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        assert_eq!(git_nested_repositories(&run, &files, Hook, Path::new("repo")), expected);
        let asked = run.asked();
        assert_eq!(asked.len(), args.len());
        for (call, expected) in asked.iter().zip(args) {
            let GitAsked::Reply(req) = call else { panic!("expected reply") };
            assert_eq!(req.cwd, Path::new("repo"));
            assert_eq!(req.args, expected);
            assert_eq!(req.limit, GitLimit::Bounded);
        }
    }
}
