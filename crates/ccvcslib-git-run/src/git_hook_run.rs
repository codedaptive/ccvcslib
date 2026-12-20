//! `git_hook_run`: one `git hook run`, holding a slot like every git, with the hooks' environment rather than the
//! reads'.
//!
//! No sibling unit tests: it runs git and a hook, which a unit test may not; its ZITs are the `commit_with_hooks_*`
//! tests in `tests/vcs/git_vcs_commit_writes.rs`, and `hook_runs_hold_the_slot_named_in_their_environment` and
//! `a_hook_inside_a_write_asks_a_question_without_waiting` in `tests/vcs/git_vcs_process_cap.rs`.

use ccvcslib_run_api::GitLimit;
use super::git_run_child::git_run_child;
use super::git_spawn_sets::git_spawn_sets;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;
use std::process::{Output, Stdio};

/// What a hook run sets after the policy's removals, in place of `git_env_sets`' three: `GIT_TERMINAL_PROMPT=0` so
/// nothing waits on a credentials prompt, and `GIT_EDITOR=:`, which git commit gives its hooks for a message given on
/// its command line. Not `LC_ALL=C`: the caller's locale is kept, since a hook's output is for a person. Not
/// `GIT_OPTIONAL_LOCKS=0`: a hook reads the repository as plain git does. `git_spawn_sets` then sets `GIT_SLOT_VAR`, so
/// the hook's own questions take the nested slot below this run's.
const HOOK_RUN_SETS: [(&str, &str); 2] = [("GIT_TERMINAL_PROMPT", "0"), ("GIT_EDITOR", ":")];

/// Runs `git <args>` (a `hook run`) in `dir` to its end with no stdin and no time limit: `git_spawn_sets` takes its
/// slot under the cap on git processes, then starts `git_command` under `policy`, its inherited-variable removal
/// applied, `HOOK_RUN_SETS` set, then this run's `env`, then `GIT_SLOT_VAR`. The slot is held while the hook run's git
/// runs (`git_run_child` says when it is freed), and the hook's own questions take the nested slot below it (or, when
/// this run holds an in-process place, one place of their own process), so they never wait on it. Under a call with a
/// deadline or a handle, in a process that inherited no slot token, the run gets a group of its own (`GitGroup`) that
/// the hook and the hook's own gits stay in, and a stop ends the whole group (`git_stop`). Git's exit status, stdout
/// and stderr whatever the exit; `git_spawn_sets`' error when it answers one (NotAWorkingCopy for a `dir` that does not
/// exist or is not a folder; Failed when git cannot be started; Unavailable when there is no git or the call is stopped
/// before it starts; Stopped when the call stops before a try to start git (`start_retry` checks before each try));
/// otherwise `git_run_child`'s error (Unavailable among others when the call is stopped, Failed when git's wait
/// failed and git was stopped or a pipe cannot be read).
pub(crate) fn git_hook_run(
    policy: GitEnvPolicy,
    dir: &Path,
    args: &[&str],
    env: &[(&str, Option<&str>)],
) -> Result<Output, VcsError> {
    let (child, slot) = git_spawn_sets(dir, args, policy, &HOOK_RUN_SETS, env, Stdio::null(), false)?;
    git_run_child(child, slot, dir, args, None, GitLimit::Unlimited)
}
