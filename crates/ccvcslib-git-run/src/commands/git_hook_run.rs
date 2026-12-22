use ccvcslib_run_api::GitLimit;
use crate::{git_run_child, read_all};
use crate::git_spawn_sets;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;
use std::process::{Output, Stdio};

const HOOK_RUN_SETS: [(&str, &str); 2] = [("GIT_TERMINAL_PROMPT", "0"), ("GIT_EDITOR", ":")];

pub(crate) fn git_hook_run(
    policy: GitEnvPolicy,
    dir: &Path,
    args: &[&str],
    env: &[(&str, Option<&str>)],
) -> Result<Output, VcsError> {
    let (child, slot) = git_spawn_sets(dir, args, policy, &HOOK_RUN_SETS, env, Stdio::null(), false)?;
    let (status, stdout, stderr) = git_run_child(child, slot, dir, args, None, GitLimit::Unlimited, read_all)?;
    Ok(Output { status, stdout, stderr })
}
