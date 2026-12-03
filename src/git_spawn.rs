//! `git_spawn`: starts every git of the crate's library code but a hook run's (`git_hook_run`), each under the cap on git
//! processes.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the runs' readers, `git_run`'s in
//! `src/git_run_tests.rs`, and the cap's in `tests/vcs/git_vcs_process_cap.rs`
//! (`the_cap_holds_at_n_across_processes`, `a_hook_inside_a_write_asks_a_question_without_waiting`).

use super::git_env_sets::git_env_sets;
use super::git_slot::GitSlot;
use super::git_spawn_sets::git_spawn_sets;
use super::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Child, Stdio};

/// Starts `git <args>` in `cwd` under `policy` with `git_env_sets`' pairs, this run's `env` and `stdin`, through
/// `git_spawn_sets`, which takes its slot first (it may wait for one to free) and names it to git in `GIT_SLOT_VAR`.
/// Some with the running git and its slot, which the caller holds until git has been waited for; None when
/// `git_spawn_sets` answers None (the call is stopped before git starts, no git, or git cannot be spawned).
pub(crate) fn git_spawn<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    stdin: Stdio,
) -> Option<(Child, GitSlot)> {
    git_spawn_sets(cwd, args, policy, &git_env_sets(policy), env, stdin)
}
