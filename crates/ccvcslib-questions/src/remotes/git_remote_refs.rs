use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::is_option_like;
use ccvcslib_text::is_usable_remote;
use ccvcslib_text::parse_ref_values;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, RefValue, VcsError};
use std::path::Path;

pub fn git_remote_refs(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    patterns: &[String],
) -> Result<Vec<RefValue>, VcsError> {
    if !is_usable_remote(remote) {
        return Err(VcsError::Failed("not a usable remote name".into()));
    }
    if patterns.iter().any(|pattern| is_option_like(pattern)) {
        return Err(VcsError::Failed("not a usable ref pattern".into()));
    }
    let mut args = [GIT_READ_CONFIG.as_slice(), &["ls-remote", "--end-of-options", remote]].concat();
    args.extend(patterns.iter().map(String::as_str));
    let reply = run.reply(&GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited))?;
    let refs = parse_ref_values(&reply_bytes(reply)?, '\t')?;
    Ok(refs.into_iter().filter(|value| !value.name.ends_with("^{}")).collect())
}
