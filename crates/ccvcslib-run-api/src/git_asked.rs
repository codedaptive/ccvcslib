use crate::{GitLockPathsRequest, GitRequest};

#[derive(Debug, Clone)]
pub enum GitAsked {
    Reply(GitRequest),
    Output(GitRequest),
    Counted(GitRequest),
    Signing(GitRequest),
    Hook(GitRequest),
    NoConfig(GitRequest),
    LockPaths(GitLockPathsRequest),
}
