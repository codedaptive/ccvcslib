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
}
