// codechi:test zut
use super::{assert_read::assert_read, git_ignored_folders};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn listing() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (Ok(GitReply::Ok(b"build/\0src/\0src/a.log\0".to_vec())), Ok(vec![b"build/".as_slice(), b"src/", b"src/a.log"])),
        #[cfg(unix)]
        (Ok(GitReply::Ok(b"out\xff/\0".to_vec())), Ok(vec![b"out\xff/".as_slice()])),
        #[cfg(not(unix))]
        (Ok(GitReply::Ok(b"ok/\0caf\xe9/\0".to_vec())), Err(VcsError::Failed("path is not valid UTF-8: caf\\xe9/".into()))),
        (Ok(GitReply::Ok(b"./\0".to_vec())), Ok(vec![])),
        (Ok(GitReply::NotAWorkingCopy), Err(VcsError::NotAWorkingCopy)),
        (Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        let answer = git_ignored_folders(&run, GitEnvPolicy::Hook, dir);
        match expected {
            Ok(names) => assert_eq!(answer.unwrap().iter().map(|p| p.as_os_str().as_encoded_bytes()).collect::<Vec<_>>(), names),
            Err(error) => assert_eq!(answer, Err(error)),
        }
        assert_read(&run, dir, &["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"]);
    }
}
