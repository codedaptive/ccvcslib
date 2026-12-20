use ccvcslib_data::{CallControl, GitEnvPolicy};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct GitLockPathsRequest {
    pub policy: GitEnvPolicy,
    pub dir: PathBuf,
    pub index: bool,
    pub refs: Vec<String>,
    pub shallow: bool,
    pub config: bool,
    pub config_worktree: bool,
    pub control: Option<CallControl>,
}
