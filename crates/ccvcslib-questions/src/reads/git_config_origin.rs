use ccvcslib_data::{ConfigSetting, GitEnvPolicy, VcsError};
use ccvcslib_run_api::{
    reply_bytes, reply_error, stderr_means_no_working_copy, GitFiles, GitLimit, GitReply, GitRequest, GitRun,
};
use ccvcslib_text::{is_config_key, parse_config_origin, top_level_line, GIT_ENV_STORED, GIT_READ_ENV};
use std::path::{Path, PathBuf};

pub fn git_config_origin(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    key: &str,
) -> Result<Option<ConfigSetting>, VcsError> {
    if !is_config_key(key) {
        return Err(VcsError::Failed("not a config key".into()));
    }
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let setting = match run.reply(&GitRequest::new(
        dir,
        &["config", "--show-scope", "--show-origin", "-z", "--get", key],
        policy,
        &env,
        None,
        GitLimit::Bounded,
    ))? {
        GitReply::Ok(out) => parse_config_origin(&out)?,
        GitReply::Exit { status: Some(1), stderr, .. } if stderr.trim().is_empty() => return Ok(None),
        other => return Err(reply_error(other)),
    };
    if setting.origin.is_absolute() {
        return Ok(Some(setting));
    }
    let base = match run.reply(&GitRequest::new(
        dir, &["rev-parse", "--show-toplevel"], policy, &env, None, GitLimit::Bounded,
    ))? {
        GitReply::Exit { status: Some(128), stderr, .. }
            if stderr.contains("this operation must be run in a work tree")
                || stderr_means_no_working_copy(&stderr) =>
        {
            files.absolute(dir).map_err(|err| VcsError::Failed(format!("{}: {err}", dir.display()).into()))?
        }
        reply => match top_level_line(&reply_bytes(reply)?) {
            line if line.is_empty() => return Err(reply_error(GitReply::Ok(Vec::new()))),
            line => PathBuf::from(line),
        },
    };
    Ok(Some(ConfigSetting { origin: base.join(&setting.origin), ..setting }))
}
