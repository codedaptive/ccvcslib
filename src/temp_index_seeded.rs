//! `TempIndex::seeded`: a `TempIndex` that starts as a copy of a working copy's index.
//!
//! No sibling unit tests: it runs git and copies a real file, which a unit test may not; its ZITs are
//! `index_as_tree`'s in `tests/vcs/git_vcs_tree_writes.rs` and `changes`' in `tests/vcs/git_vcs_changes.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::reply_utf8_line::reply_utf8_line;
use super::temp_index::TempIndex;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

impl TempIndex {
    /// A `TempIndex` holding a copy of the index git uses in `dir`, so runs on it leave the real index untouched.
    /// One bounded read under `policy`, `git -c diff.autoRefreshIndex=false rev-parse --path-format=absolute
    /// --git-path index` with `GIT_ENV_STORED`, then `env` as the run's own variables (a read question passes
    /// `GIT_READ_ENV`, a write none), names the index file (one line, read strictly by `reply_utf8_line`, since a
    /// trimmed path could name another file); git's failure is Failed with its exit code, Unavailable when git cannot
    /// run. That file is copied to `path()`. A working copy with no index file yet gets no copy, which git reads as an
    /// empty index; any other copy error is Failed naming both paths.
    pub(crate) fn seeded(
        policy: GitEnvPolicy,
        dir: &Path,
        env: &[(&str, Option<&str>)],
    ) -> Result<TempIndex, VcsError> {
        let read = ["rev-parse", "--path-format=absolute", "--git-path", "index"];
        let args = [GIT_READ_CONFIG.as_slice(), &read].concat();
        let env = [GIT_ENV_STORED.as_slice(), env].concat();
        let reply = git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded);
        let real = reply_utf8_line(reply)?;
        let temp = TempIndex::make()?;
        match std::fs::copy(&real, temp.path()) {
            Ok(_) => Ok(temp),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(temp),
            Err(error) => Err(VcsError::Failed(
                format!("cannot copy the index {real} to {}: {error}", temp.path().display()).into(),
            )),
        }
    }
}
