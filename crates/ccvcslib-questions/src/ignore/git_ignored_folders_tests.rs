// codechi:test zut
use super::{assert_read::assert_read, git_ignored_folders};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn listing() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (Ok(GitReply::Ok(b"build/\0src/\0src/a.log\0".to_vec())), Ok(vec!["build/".into(), "src/".into(), "src/a.log".into()])),
        (Ok(GitReply::Ok(b"./\0".to_vec())), Ok(vec![])),
        (Ok(GitReply::NotAWorkingCopy), Err(VcsError::NotAWorkingCopy)),
        (Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        assert_eq!(git_ignored_folders(&run, GitEnvPolicy::Hook, dir), expected);
        assert_read(&run, dir, &["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"]);
    }
}
