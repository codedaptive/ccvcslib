use crate::git_program;
use ccvcslib_text::git_env_removed;
use ccvcslib_data::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};

pub(crate) fn git_command<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    sets: &[(&str, &str)],
    env: &[(&str, Option<&str>)],
    stdin: Stdio,
) -> Option<Command> {
    Some(build_command(git_program()?, cwd, args, policy, sets, env, stdin))
}

pub(super) fn build_command<S: AsRef<OsStr>>(
    program: impl AsRef<Path>,
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    sets: &[(&str, &str)],
    env: &[(&str, Option<&str>)],
    stdin: Stdio,
) -> Command {
    let mut command = Command::new(program.as_ref());
    command.args(args).current_dir(cwd).stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped());
    for name in git_env_removed(policy, std::env::vars_os().map(|(name, _)| name)) {
        command.env_remove(name);
    }
    command.envs(sets.iter().copied());
    for &(name, value) in env {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    command.env("GIT_TERMINAL_PROMPT", "0");
    command
}
