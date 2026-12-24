use super::build_command::build_command;
use crate::git_program;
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
