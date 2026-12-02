//! `git_spawn`: starts every git of the crate's library code but a hook run's (`git_hook_run`), each under the cap on git
//! processes.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the runs' readers, `git_run`'s in
//! `src/git_run_tests.rs`, and the cap's in `tests/vcs/git_vcs_process_cap.rs`
//! (`the_cap_holds_at_n_across_processes`, `a_hook_inside_a_write_asks_a_question_without_waiting`).

use super::git_command::git_command;
use super::git_env_sets::git_env_sets;
use super::git_slot::GitSlot;
use super::take_git_slot::take_git_slot;
use super::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Child, Stdio};

/// Starts `git_command`'s `git <args>` in `cwd` under `policy` with `git_env_sets`' pairs, this run's `env` and
/// `stdin`, after taking its slot (`take_git_slot`, which may wait for one to free). Some with the running git and its
/// slot, which the caller holds until git has been waited for; None when there is no git (`git_command`, checked
/// first, so no slot is taken) or git cannot be spawned (the slot is then dropped, freeing it).
pub(crate) fn git_spawn<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    stdin: Stdio,
) -> Option<(Child, GitSlot)> {
    let mut command = git_command(cwd, args, policy, &git_env_sets(policy), env, stdin)?;
    let slot = take_git_slot();
    Some((command.spawn().ok()?, slot))
}
