//! `git_partial_paths`: the cone folders a partial (sparse) working copy holds.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::parse_partial_paths;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git -c core.sparseCheckoutCone=true sparse-checkout list` in `dir`, then the same with `=false`, read by
/// `parse_partial_paths`: the cone folders in git's sorted order, an empty cone an empty list, and Failed("not cone
/// mode") when the patterns are not cone patterns. Two runs because a successful run keeps no stderr, where git says it
/// fell back from cone mode; the raw patterns of the second run tell it instead. A working copy that is not partial is
/// git's own error on the first run (`this worktree is not sparse`, exit 128), Failed with its exit code; outside a
/// working copy NotAWorkingCopy. Both bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) and then the
/// cone `-c` before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub fn git_partial_paths(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let list = |cone: &str| {
        let args = [GIT_READ_CONFIG.as_slice(), &["-c", cone, "sparse-checkout", "list"]].concat();
        reply_bytes(git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded))
    };
    let cone = list("core.sparseCheckoutCone=true")?;
    parse_partial_paths(&cone, &list("core.sparseCheckoutCone=false")?)
}
