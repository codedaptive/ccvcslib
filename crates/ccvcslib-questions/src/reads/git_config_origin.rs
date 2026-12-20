use ccvcslib_data::{ConfigSetting, GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, reply_error, GitFiles, GitLimit, GitReply, GitRequest, GitRun};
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
    let mut request = GitRequest {
        cwd: dir.into(),
        args: ["config", "--show-scope", "--show-origin", "-z", "--get", key].map(Into::into).into(),
        policy,
        env: GIT_ENV_STORED.into_iter().chain(GIT_READ_ENV)
            .map(|(k, v)| (k.into(), v.map(Into::into))).collect(),
        stdin: None,
        limit: GitLimit::Bounded,
        control: None,
    };
    let setting = match run.reply(&request)? {
        GitReply::Ok(out) => parse_config_origin(&out)?,
        GitReply::Exit { status: Some(1), stderr, .. } if stderr.trim().is_empty() => return Ok(None),
        other => return Err(reply_error(other)),
    };
    if setting.origin.is_absolute() {
        return Ok(Some(setting));
    }
    request.args = vec!["rev-parse".into(), "--show-toplevel".into()];
    let base = match run.reply(&request)? {
        GitReply::Exit { status: Some(128), stderr, .. }
            if stderr.contains("this operation must be run in a work tree")
                || stderr.to_lowercase().contains("not a git repository") =>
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
