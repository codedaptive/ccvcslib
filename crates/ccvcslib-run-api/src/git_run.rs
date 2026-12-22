use crate::{GitLockPathsRequest, GitReply, GitRequest};
use ccvcslib_data::VcsError;
use std::path::PathBuf;
use std::process::{ExitStatus, Output};

pub trait GitRun {
    fn reply(&self, request: &GitRequest) -> Result<GitReply, VcsError>;
    fn output(&self, request: &GitRequest) -> Result<Output, VcsError>;
    fn counted(&self, request: &GitRequest) -> Result<(ExitStatus, u64, Vec<u8>), VcsError>;
    fn object_heads(&self, request: &GitRequest, max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError>;
    fn signing(&self, request: &GitRequest) -> Result<GitReply, VcsError>;
    fn hook(&self, request: &GitRequest) -> Result<Output, VcsError>;
    fn no_config(&self, request: &GitRequest) -> Result<GitReply, VcsError>;
    fn lock_paths(&self, request: &GitLockPathsRequest) -> Result<Vec<PathBuf>, VcsError>;
    fn armed(&self) -> bool;
    fn locks_left_after<T>(&self, locks: &[PathBuf], run: impl FnOnce() -> T) -> (T, Vec<PathBuf>);
    fn program(&self) -> Result<PathBuf, VcsError>;
}
