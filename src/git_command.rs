//! `git_command`: the `git <args>` command `git_spawn`, the crate's one git spawn, starts.
//!
//! No sibling unit tests: what it builds is only seen by running git, which a unit test may not; its ZITs are the
//! readers of the runs over `git_spawn`, `git_run`'s in `src/git_run_tests.rs`, the commit's in `tests/vcs/git_vcs_commit_writes.rs` and
//! `listing_size`'s in `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::git_env_sets::git_env_sets;
use super::git_program::git_program;
use super::{git_env_removed, GitEnvPolicy};
use std::path::Path;
use std::process::{Command, Stdio};

/// `git <args>` in `cwd`, stdin from `stdin`, stdout and stderr piped, with the inherited variables `git_env_removed`
/// picks under `policy` removed, then `git_env_sets`' pairs set, then this run's own `env` applied in order:
/// `(name, Some(value))` sets `name`, `(name, None)` removes it. Each step comes after the one before because a command
/// keeps the last write per name: under Hook the removal takes every inherited `GIT_*` name, so a pair set before it
/// would be erased, and `env` comes last so one run can fix or drop a name whatever the caller's environment or the
/// policy left. The program is `git_program`'s, found once on absolute `PATH` entries only, never a git in the working
/// folder; None when there is none. `git_spawn` starts it after taking git's slot.
pub(crate) fn git_command(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    stdin: Stdio,
) -> Option<Command> {
    let mut command = Command::new(git_program()?);
    command.args(args).current_dir(cwd).stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped());
    for name in git_env_removed(policy, std::env::vars_os().map(|(name, _)| name)) {
        command.env_remove(name);
    }
    command.envs(git_env_sets(policy));
    for &(name, value) in env {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    Some(command)
}
