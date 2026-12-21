use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitLimit, GitRun, reply_line};
use ccvcslib_text::{GIT_ENV_STORED, is_full_revision_id};
use crate::git_request;
use std::path::Path;

pub fn git_write_blob(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, bytes: &[u8]) -> Result<Revision, VcsError> {
    let args = ["hash-object", "-w", "--no-filters", "--stdin"];
    let id = reply_line(run.reply(&git_request(dir, &args, policy, &GIT_ENV_STORED, Some(bytes), GitLimit::Bounded))?)?;
    if !is_full_revision_id(&id) {
        return Err(VcsError::Failed(format!("hash-object answered no blob id: {id:?}").into()));
    }
    Ok(Revision(id))
}
