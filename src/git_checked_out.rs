//! `git_checked_out`: the branch and commit a working copy has checked out, in one git run.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_checked_out::parse_checked_out;
use super::reply_bytes::reply_bytes;
use super::{CheckedOut, GitEnvPolicy, VcsError};
use std::path::Path;

/// `git status --porcelain=v2 --branch -z --untracked-files=no --no-renames --ignore-submodules=all` in `dir`, read by
/// `parse_checked_out`: the full ref HEAD names (None when detached) and its commit (None when unborn). One run, so the
/// two stood together: `status` prints both for this working copy alone, an unborn branch's name included, while
/// `symbolic-ref` and `rev-parse` each print one. The flags only drop work the headers do not need (untracked files,
/// rename detection, submodule scans). A branch with an upstream also gets its upstream headers, which the parser does
/// not read. Outside a working copy NotAWorkingCopy; any other git error Failed. Bounded, with
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, as every read of questions 31 and after
/// passes it, `GIT_ENV_STORED` and `GIT_READ_ENV`, so the commit is the stored one. Status leaves the index untouched
/// through `GIT_OPTIONAL_LOCKS=0` (`git_env_sets`), not the config.
pub(crate) fn git_checked_out(policy: GitEnvPolicy, dir: &Path) -> Result<CheckedOut, VcsError> {
    let command = [
        "status",
        "--porcelain=v2",
        "--branch",
        "-z",
        "--untracked-files=no",
        "--no-renames",
        "--ignore-submodules=all",
    ];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    parse_checked_out(&reply_bytes(reply)?)
}
