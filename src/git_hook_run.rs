//! `git_hook_run`: one `git hook run`, holding no slot, with the hooks' environment rather than the reads'.
//!
//! No sibling unit tests: it runs git and a hook, which a unit test may not; its ZITs are the `commit_with_hooks_*`
//! tests in `tests/vcs/git_vcs_commit_writes.rs` and `a_hook_inside_a_write_asks_a_question_without_waiting` in
//! `tests/vcs/git_vcs_process_cap.rs`.

use super::git_command::git_command;
use super::git_limit::GitLimit;
use super::git_run_child::git_run_child;
use super::git_slot::GitSlot;
use super::GitEnvPolicy;
use std::path::Path;
use std::process::{Output, Stdio};

/// What a hook run sets after the policy's removals, in place of `git_env_sets`' four: `GIT_TERMINAL_PROMPT=0` so
/// nothing waits on a credentials prompt, `CCVCSLIB_IN_GIT=1` so the hook's own questions take no slot, and
/// `GIT_EDITOR=:`, which git commit gives its hooks for a message given on its command line. Not
/// `LC_ALL=C`: the caller's locale is kept, since a hook's output is for a person. Not `GIT_OPTIONAL_LOCKS=0`: a hook
/// reads the repository as plain git does.
const HOOK_RUN_SETS: [(&str, &str); 3] =
    [("GIT_TERMINAL_PROMPT", "0"), ("CCVCSLIB_IN_GIT", "1"), ("GIT_EDITOR", ":")];

/// Runs `git <args>` (a `hook run`) in `dir` to its end with no stdin and no time limit: `git_command` under `policy`,
/// its inherited-variable removal applied, `HOOK_RUN_SETS` set, then this run's `env`. It takes no slot under the
/// cap on git processes: this git only waits on the repository's hook, a program other than git that runs as long as
/// the repository makes it, and a slot held that long would hold up the user's other gits. Some with git's exit
/// status, stdout and stderr whatever the exit; None when there is no git, it cannot be spawned, or `git_run_child`
/// answers None.
pub(crate) fn git_hook_run(
    policy: GitEnvPolicy,
    dir: &Path,
    args: &[&str],
    env: &[(&str, Option<&str>)],
) -> Option<Output> {
    let child = git_command(dir, args, policy, &HOOK_RUN_SETS, env, Stdio::null())?.spawn().ok()?;
    git_run_child(child, GitSlot { held: None }, dir, args, None, GitLimit::Unlimited)
}
