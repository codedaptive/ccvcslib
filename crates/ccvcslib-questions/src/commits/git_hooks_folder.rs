use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_run_api::GitReply;
use super::hook_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::reply_error;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, HooksFolder, VcsError};
use std::path::{Path, PathBuf};

pub fn git_hooks_folder(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<HooksFolder, VcsError> {
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let read = |command: &[&str]| {
        let args = [GIT_READ_CONFIG.as_slice(), command].concat();
        run.reply(&hook_request(policy, dir, &args, &env, GitLimit::Bounded))
    };
    let folder = reply_utf8_line(read(&["rev-parse", "--path-format=absolute", "--git-path", "hooks"])?)?;
    let configured = configured_reply(read(&["config", "--get", "core.hooksPath"])?)?;
    Ok(HooksFolder { folder: PathBuf::from(folder), configured })
}

fn configured_reply(reply: GitReply) -> Result<Option<String>, VcsError> {
    match reply {
        GitReply::Ok(mut bytes) => {
            if bytes.last() == Some(&b'\n') {
                bytes.pop();
            }
            String::from_utf8(bytes).map(Some).map_err(|_| VcsError::Failed("answer is not UTF-8".into()))
        }
        GitReply::Exit { status: Some(1), .. } => Ok(None),
        other => Err(reply_error(other)),
    }
}
