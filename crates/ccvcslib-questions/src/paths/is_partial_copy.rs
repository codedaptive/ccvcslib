use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply, GitRun, reply_error};
use ccvcslib_text::GIT_READ_CONFIG;
use crate::git_request;
use std::path::Path;

pub(crate) fn is_partial_copy(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
    config: &[&str],
    limit: GitLimit,
) -> Result<bool, VcsError> {
    let read = ["config", "--type=bool", "--get", "core.sparseCheckout"];
    let args = [config, GIT_READ_CONFIG.as_slice(), &read].concat();
    match run.reply(&git_request(dir, &args, policy, env, None, limit))? {
        GitReply::Ok(out) => Ok(String::from_utf8_lossy(&out).trim() == "true"),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        refused => Err(reply_error(refused)),
    }
}
