use super::object_batch_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::GitRun;
use std::path::Path;

pub fn git_stored_contents_up_to(
    run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, ids: &[String], max_bytes: u64,
) -> Result<Vec<Vec<u8>>, VcsError> {
    let Some(request) = object_batch_request(dir, policy, ids)? else {
        return Ok(Vec::new());
    };
    let heads = run.object_heads(&request, max_bytes)?;
    if heads.len() != ids.len() {
        return Err(VcsError::Failed(format!("cat-file: expected {} objects, got {}", ids.len(), heads.len()).into()));
    }
    Ok(heads)
}
