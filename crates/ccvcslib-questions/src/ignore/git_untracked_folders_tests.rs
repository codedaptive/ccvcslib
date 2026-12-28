// codechi:test zut
use super::{assert_read::assert_read, git_untracked_folders};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn listing() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (Ok(GitReply::Ok(b"clone/\0src/new file\0".to_vec())), Ok(vec![b"clone/".as_slice(), b"src/new file"])),
        #[cfg(unix)]
        (Ok(GitReply::Ok(b"dir\xe9/\0".to_vec())), Ok(vec![b"dir\xe9/".as_slice()])),
        (Ok(GitReply::Ok(b"./\0".to_vec())), Ok(vec![])),
        (Ok(GitReply::NotAWorkingCopy), Err(VcsError::NotAWorkingCopy)),
        (Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        let answer = git_untracked_folders(&run, GitEnvPolicy::Hook, dir);
        match expected {
            Ok(names) => assert_eq!(answer.unwrap().iter().map(|p| p.as_os_str().as_encoded_bytes()).collect::<Vec<_>>(), names),
            Err(error) => assert_eq!(answer, Err(error)),
        }
        assert_read(&run, dir, &["ls-files", "-z", "-o", "--exclude-standard", "--directory"]);
    }
}
