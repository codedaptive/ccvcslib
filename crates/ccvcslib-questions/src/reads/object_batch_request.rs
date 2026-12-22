use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::{is_revision_id, GIT_ENV_STORED, GIT_READ_CONFIG, GIT_READ_ENV};
use std::path::Path;

pub(crate) fn object_batch_request(
    dir: &Path, policy: GitEnvPolicy, ids: &[String],
) -> Result<Option<GitRequest>, VcsError> {
    if ids.is_empty() {
        return Ok(None);
    }
    if !ids.iter().all(|id| is_revision_id(id)) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let input: Vec<u8> = ids.iter().flat_map(|id| [id.as_bytes(), b"\n"]).flatten().copied().collect();
    let args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    Ok(Some(GitRequest::new(dir, &args, policy, &env, Some(&input), GitLimit::Unlimited)))
}
