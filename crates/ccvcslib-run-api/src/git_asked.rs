use crate::{GitLockPathsRequest, GitRequest};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum GitAsked {
    Reply(GitRequest),
    Output(GitRequest),
    Counted(GitRequest),
    ObjectHeads(GitRequest, u64),
    Signing(GitRequest),
    Hook(GitRequest),
    NoConfig(GitRequest),
    LockPaths(GitLockPathsRequest),
    Armed,
    LocksLeftAfter(Vec<PathBuf>),
    Program,
}
