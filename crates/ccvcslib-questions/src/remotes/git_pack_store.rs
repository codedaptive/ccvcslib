use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply, GitRun, reply_error};
use ccvcslib_text::GIT_ENV_STORED;
use crate::git_request;
use std::path::Path;

pub fn git_pack_store(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let args = ["maintenance", "run", "--task=gc"];
    let locks = run.lock_paths(&crate::git_lock_request(
        policy, dir, false, &["packed-refs".into()], false, false, false,
    ))?;
    let request = git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&request));
    match reply? {
        GitReply::Ok(_) => Ok(()),
        reply => Err(reply_error(reply)),
    }
}
