use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply, GitRun, reply_error};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, GIT_READ_ENV, read_gpgsign};
use crate::git_request;
use std::path::Path;

pub(crate) fn git_commit_gpgsign(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let command = ["config", "-z", "--type=bool", "--get", "commit.gpgsign"];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    match run.reply(&git_request(dir, &args, policy, &env, None, GitLimit::Bounded))? {
        GitReply::Ok(out) => read_gpgsign(&out),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
