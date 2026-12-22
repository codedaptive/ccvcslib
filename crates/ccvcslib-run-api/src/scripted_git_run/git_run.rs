use super::ScriptedGitRun;
use crate::{GitAsked, GitLockPathsRequest, GitReply, GitRequest, GitRun, GitScripted};
use ccvcslib_data::VcsError;
use std::path::PathBuf;
use std::process::{ExitStatus, Output};

impl GitRun for ScriptedGitRun {
    fn reply(&self, request: &GitRequest) -> Result<GitReply, VcsError> {
        match self.next(GitAsked::Reply(request.clone())) {
            Some(GitScripted::Reply(answer)) => answer,
            _ => panic!("reply: missing or wrong scripted answer"),
        }
    }

    fn output(&self, request: &GitRequest) -> Result<Output, VcsError> {
        match self.next(GitAsked::Output(request.clone())) {
            Some(GitScripted::Output(answer)) => answer,
            _ => panic!("output: missing or wrong scripted answer"),
        }
    }

    fn counted(&self, request: &GitRequest) -> Result<(ExitStatus, u64, Vec<u8>), VcsError> {
        match self.next(GitAsked::Counted(request.clone())) {
            Some(GitScripted::Counted(answer)) => answer,
            _ => panic!("counted: missing or wrong scripted answer"),
        }
    }

    fn object_heads(&self, request: &GitRequest, max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        let Some(GitScripted::Batch(stdout)) = self.next(GitAsked::ObjectHeads(request.clone(), max_bytes)) else {
            panic!("object_heads: missing or wrong scripted answer");
        };
        let mut cut = crate::ObjectHeadsCut::new(max_bytes);
        cut.push(&stdout?)?;
        cut.finish()
    }

    fn signing(&self, request: &GitRequest) -> Result<GitReply, VcsError> {
        match self.next(GitAsked::Signing(request.clone())) {
            Some(GitScripted::Reply(answer)) => answer,
            _ => panic!("signing: missing or wrong scripted answer"),
        }
    }

    fn hook(&self, request: &GitRequest) -> Result<Output, VcsError> {
        match self.next(GitAsked::Hook(request.clone())) {
            Some(GitScripted::Output(answer)) => answer,
            _ => panic!("hook: missing or wrong scripted answer"),
        }
    }

    fn no_config(&self, request: &GitRequest) -> Result<GitReply, VcsError> {
        match self.next(GitAsked::NoConfig(request.clone())) {
            Some(GitScripted::Reply(answer)) => answer,
            _ => panic!("no_config: missing or wrong scripted answer"),
        }
    }

    fn lock_paths(&self, request: &GitLockPathsRequest) -> Result<Vec<PathBuf>, VcsError> {
        match self.next(GitAsked::LockPaths(request.clone())) {
            Some(GitScripted::LockPaths(answer)) => answer,
            _ => panic!("lock_paths: missing or wrong scripted answer"),
        }
    }

    fn armed(&self) -> bool {
        match self.next(GitAsked::Armed) {
            Some(GitScripted::Armed(answer)) => answer,
            _ => panic!("armed: missing or wrong scripted answer"),
        }
    }

    fn locks_left_after<T>(&self, locks: &[PathBuf], run: impl FnOnce() -> T) -> (T, Vec<PathBuf>) {
        match self.next(GitAsked::LocksLeftAfter(locks.to_vec())) {
            Some(GitScripted::LocksLeft(paths)) => (run(), paths),
            _ => panic!("locks_left_after: missing or wrong scripted answer"),
        }
    }

    fn program(&self) -> Result<PathBuf, VcsError> {
        match self.next(GitAsked::Program) {
            Some(GitScripted::Program(answer)) => answer,
            _ => panic!("program: missing or wrong scripted answer"),
        }
    }
}
