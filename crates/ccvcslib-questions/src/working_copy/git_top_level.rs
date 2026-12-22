use ccvcslib_run_api::{reply_bytes, reply_error, GitLimit, GitReply, GitRequest, GitRun};
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::top_level_line;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

pub(crate) fn git_top_level(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
) -> Result<PathBuf, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-toplevel"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), env].concat();
    let request = GitRequest::new(dir, &args, policy, &env, None, GitLimit::Bounded);
    let line = top_level_line(&reply_bytes(run.reply(&request)?)?);
    if line.is_empty() {
        return Err(reply_error(GitReply::Ok(Vec::new())));
    }
    Ok(PathBuf::from(line))
}
