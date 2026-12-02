//! `git_run`: the crate's bounded git run over `git_spawn` with stdin closed, for the read questions that pass no
//! per-run variables; those that do call `git_run_with_input`. The build id's two reads (`working_tree_diff`,
//! `untracked_entries`) run with no time limit.

use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// `git_run_with_input` with no per-run variables, no input and `GitLimit::Bounded`: `git <args>` in `cwd` with
/// stdin closed, stopped when stuck or past its cap, its environment set by `policy` as `git_run_output` says.
pub(crate) fn git_run(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    git_run_with_input(cwd, args, policy, &[], None, GitLimit::Bounded)
}
