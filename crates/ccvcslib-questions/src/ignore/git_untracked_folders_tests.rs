// codechi:test zut
use super::{assert_read::assert_read, git_untracked_folders};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn listing() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (Ok(GitReply::Ok(b"clone/\0src/new file\0".to_vec())), Ok(vec!["clone/".into(), "src/new file".into()])),
        (Ok(GitReply::Ok(b"./\0".to_vec())), Ok(vec![])),
        (Ok(GitReply::NotAWorkingCopy), Err(VcsError::NotAWorkingCopy)),
        (Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        assert_eq!(git_untracked_folders(&run, GitEnvPolicy::Hook, dir), expected);
        assert_read(&run, dir, &["ls-files", "-z", "-o", "--exclude-standard", "--directory"]);
    }
}
