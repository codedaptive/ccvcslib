//! `git_spawn_sets`: starts one git under the cap on git processes, with the variables its caller sets, in a group of
//! its own when the call gives it one; every git the crate's library code starts is started here (`git_spawn`,
//! `git_hook_run`).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the cap's in
//! `tests/vcs/git_vcs_process_cap.rs` (`the_cap_holds_at_n_across_processes`,
//! `hook_runs_hold_the_slot_named_in_their_environment`) and the commits' in `tests/vcs/git_vcs_commit_writes.rs`.

use super::call_scope::CallScope;
use super::git_command::git_command;
use super::git_slot::GitSlot;
use super::git_slot_var::GIT_SLOT_VAR;
use super::take_git_slot::take_git_slot;
use super::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Child, Stdio};

/// Answers None at once when the call armed on this thread is already stopped (`CallScope::check`), so a stopped call
/// takes no slot and starts no git. Otherwise takes git's slot first (`take_git_slot`, which may wait for one to free),
/// then builds `git_command`'s `git <args>` in `cwd` under `policy` with `sets`, this run's `env` and `stdin`, then sets
/// `GIT_SLOT_VAR` to the slot's token after them all, so no run's pairs can change it (a path may not be UTF-8, so it
/// is set as it is), and starts it with the slot's `GitGroup`: in a group of its own only when the slot's group is
/// the git's own (`GitGroup::own`), else in this process's group. Some with the running git and its slot, which the
/// caller holds while git runs (`git_run_child`, `git_run_counted`); None when the call is stopped before or during
/// the slot's wait, there is no git, or git cannot be spawned (the slot is then dropped, freeing it).
pub(crate) fn git_spawn_sets<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    sets: &[(&str, &str)],
    env: &[(&str, Option<&str>)],
    stdin: Stdio,
) -> Option<(Child, GitSlot)> {
    if CallScope::check().is_some() {
        return None;
    }
    let mut slot = take_git_slot()?;
    let mut command = git_command(cwd, args, policy, sets, env, stdin)?;
    command.env(GIT_SLOT_VAR, &slot.token);
    slot.group.start(&mut command);
    let child = command.spawn().ok()?;
    slot.group.join(&child);
    Some((child, slot))
}
