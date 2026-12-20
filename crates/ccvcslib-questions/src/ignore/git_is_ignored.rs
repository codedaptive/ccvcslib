use super::read_request;
use ccvcslib_run_api::{GitFiles, GitRun};
use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

pub fn git_is_ignored(run: &impl GitRun, files: &impl GitFiles, policy: GitEnvPolicy, dir: &Path, path: &Path) -> Result<bool, VcsError> {
    let joined = dir.join(path);
    let absolute = files.absolute(&joined).unwrap_or(joined);
    match run.reply(&read_request(policy, dir, &["check-ignore", "-q", &absolute.to_string_lossy()]))? {
        GitReply::Ok(_) => Ok(true),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
