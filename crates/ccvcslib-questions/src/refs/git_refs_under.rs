use crate::git_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_text::parse_ref_values;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, RefValue, VcsError};
use std::path::Path;

pub fn git_refs_under(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, prefix: &str) -> Result<Vec<RefValue>, VcsError> {
    if !prefix.is_empty() && !prefix.starts_with("refs/") {
        return Err(VcsError::Failed("not a full ref name".into()));
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["for-each-ref", "--format=%(objectname) %(refname)"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let stdout = reply_bytes(run.reply(&git_request(dir, &args, policy, &env, None, GitLimit::Unlimited))?)?;
    let refs = parse_ref_values(&stdout, ' ')?;
    Ok(refs.into_iter().filter(|value| value.name.starts_with(prefix)).collect())
}
