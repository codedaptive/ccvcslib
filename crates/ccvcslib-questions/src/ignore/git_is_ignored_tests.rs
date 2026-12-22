// codechi:test zut
use super::{assert_read::assert_read, git_is_ignored};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitFilesAsked, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::path::Path;

#[test]
fn check_path() {
    let exit = |status| Ok(GitReply::Exit {
        status: Some(status), stderr: "not a git repository".into(), args: vec![], signal: None,
    });
    for (dir, name, joined, argument, reply, expected) in [
        ("repo", "a", "repo/a", r"cwd\repo\a", Ok(GitReply::Ok(vec![])), Ok(true)),
        ("repo", "b", "repo/b", r"cwd\repo\b", exit(1), Ok(false)),
        ("repo", "c", "repo/c", r"cwd\repo\c", exit(128), Err(VcsError::NotAWorkingCopy)),
        ("", "", "", "", Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
        #[cfg(unix)]
        ("repo", "/a", "/a", "/a", Ok(GitReply::Ok(vec![])), Ok(true)),
        #[cfg(windows)]
        ("repo", r"C:\a", r"C:\a", r"C:\a", Ok(GitReply::Ok(vec![])), Ok(true)),
    ] {
        let files = ScriptedGitFiles::new(vec![], None);
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        let dir = Path::new(dir);
        assert_eq!(git_is_ignored(&run, &files, GitEnvPolicy::Hook, dir, Path::new(name)), expected);
        assert_eq!(files.asked(), [GitFilesAsked::Absolute(joined.into())]);
        let argument = argument.replace('\\', std::path::MAIN_SEPARATOR_STR);
        assert_read(&run, dir, &["check-ignore", "-q", &argument]);
    }
}
