use super::object_batch_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitRun};
use ccvcslib_text::parse_object_batch;
use std::path::Path;

pub fn git_stored_contents(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
    let Some(request) = object_batch_request(dir, policy, ids)? else {
        return Ok(Vec::new());
    };
    parse_object_batch(&reply_bytes(run.reply(&request)?)?, ids.len())
}
