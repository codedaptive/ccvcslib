use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_text::is_usable_remote;
use ccvcslib_text::parse_push_urls;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

pub fn git_remote_push_urls(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
) -> Result<Vec<String>, VcsError> {
    if !is_usable_remote(remote) {
        return Err(VcsError::Failed("not a usable remote name".into()));
    }
    let command = ["remote", "get-url", "--push", "--all", "--end-of-options", remote];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = run.reply(&GitRequest::new(
        dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded,
    ))?;
    parse_push_urls(&reply_bytes(reply)?)
}
