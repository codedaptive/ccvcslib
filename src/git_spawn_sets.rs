//! `git_spawn_sets`: starts one git under the cap on git processes, with the variables its caller sets, in a group of
//! its own when the call gives it one or it is the signing run; every git the crate's library code starts is started
//! here (`git_spawn`, `git_hook_run`, `git_run_signing`). A `cwd` that does not exist or is not a folder answers
//! NotAWorkingCopy here, before any slot is taken. A git the system refuses to start is Failed (`start_retry`, which
//! on every system but Windows tries EAGAIN, EMFILE and ENFILE twice more while the slot is kept; Windows answers at
//! once; a call stopped between tries is Stopped).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the cap's in
//! `tests/vcs/git_vcs_process_cap.rs` (`the_cap_holds_at_n_across_processes`,
//! `hook_runs_hold_the_slot_named_in_their_environment`), the commits' in `tests/vcs/git_vcs_commit_writes.rs` and the
//! signed commits' in `tests/vcs/git_vcs_signed_commits.rs`.

use super::call_scope::CallScope;
use super::git_command::git_command;
use super::git_slot::GitSlot;
use super::git_slot_var::GIT_SLOT_VAR;
use super::not_a_folder::not_a_folder;
use super::start_retry::start_retry;
use super::take_git_slot::take_git_slot;
use super::{GitEnvPolicy, VcsError};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};

/// Answers Unavailable at once when the call armed on this thread is already stopped (`CallScope::check`), so a
/// stopped call takes no slot and starts no git; then NotAWorkingCopy, taking no slot and starting no git, when `cwd`
/// does not exist or is not a folder (`not_a_folder`). Otherwise takes git's slot first (`take_git_slot`, which may
/// wait for one to free), then builds `git_command`'s `git <args>` in `cwd` under `policy` with `sets`, this run's
/// `env` and `stdin`, then sets `GIT_SLOT_VAR` to the slot's token after them all, so no run's pairs can change it (a
/// path may not be UTF-8, so it is set as it is), marks the slot's `GitGroup` as the signing run's when `session` is
/// true (`GitGroup::session`), and starts it with that group: the signing run in a group of its own whatever the call
/// (a new session on macOS and Linux, with no console window and in a job object of its own on Windows: section 27,
/// steps 5 and 6); any other git in a group of its own only when the slot's group is the git's own (`GitGroup::own`),
/// else in this process's group. The running git and its slot, which the caller holds while git runs
/// (`git_run_child`, `git_run_counted`). Unavailable too when the call is stopped during the slot's wait or there is
/// no git; when git cannot be started, `start_retry`'s answer: Failed (on every system but Windows after two more
/// tries keeping the slot for EAGAIN, EMFILE and ENFILE; on Windows at once), or Stopped when the call stops before a
/// try to start git (`start_retry` checks before each try). On any error the slot is dropped, freeing it.
pub(crate) fn git_spawn_sets<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    sets: &[(&str, &str)],
    env: &[(&str, Option<&str>)],
    stdin: Stdio,
    session: bool,
) -> Result<(Child, GitSlot), VcsError> {
    if CallScope::check().is_some() {
        return Err(VcsError::Unavailable);
    }
    if not_a_folder(std::fs::metadata(cwd).map(|found| found.is_dir())) {
        return Err(VcsError::NotAWorkingCopy);
    }
    let mut slot = take_git_slot().ok_or(VcsError::Unavailable)?;
    let mut command = git_command(cwd, args, policy, sets, env, stdin).ok_or(VcsError::Unavailable)?;
    command.env(GIT_SLOT_VAR, &slot.token);
    slot.group.session = session;
    slot.group.start(&mut command);
    let program = PathBuf::from(command.get_program());
    let child = start_retry(&program, cwd, args, || command.spawn(), std::thread::sleep)?;
    slot.group.join(&child);
    Ok((child, slot))
}
