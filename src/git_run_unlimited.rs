//! `git_run_unlimited`: the crate's git run over `git_spawn` with stdin closed and no time limit, for the questions
//! that copy a repository or write its index. The working-copy writes 61 to 67 give git an environment, so they use
//! `git_run_with_input` instead; the build id's two reads give `GIT_READ_ENV`, so they do too.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the write questions' tests in
//! `tests/vcs/git_vcs_runner_writes.rs` and `tests/vcs/git_vcs_working_copy_at.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// `git_run_with_input` with `GIT_ENV_STORED` as its per-run variables, no input and `GitLimit::Unlimited`:
/// `git <args>` in `cwd` with stdin closed, waited for until it exits, its environment set by `policy` as
/// `git_run_output` says. No `GIT_READ_CONFIG`: its callers are writes, and a write's own read through it puts
/// `GIT_READ_CONFIG` in its `args` itself.
pub(crate) fn git_run_unlimited(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    git_run_with_input(cwd, args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited)
}
