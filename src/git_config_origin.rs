//! `git_config_origin`: a configuration key's value in a folder, with the scope and file it came from (question 92).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its parser (`parse_config_origin`) and its key check
//! (`is_config_key`) have their own; it is proved by tests/vcs/git_vcs_config_origin.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::is_config_key::is_config_key;
use super::parse_config_origin::parse_config_origin;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::top_level_line::top_level_line;
use super::{ConfigSetting, GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git config --show-scope --show-origin -z --get <key>` in `dir`, read by `parse_config_origin`, after
/// `is_config_key` refuses a key that starts with `-` or holds a NUL or line break (Failed("not a config key"), no git
/// run). Bounded, with `GIT_ENV_STORED` and `GIT_READ_ENV` and without `GIT_READ_CONFIG`: `git config` reads no index,
/// and with the crate's `-c diff.autoRefreshIndex=false` a question for that key would answer the crate's setting.
/// A relative origin is joined to the folder git worked in (section 28), found by `absolute_origin`. Exit 1 with
/// nothing on stderr (no file sets `key`) is None; any other reply as `reply_error` reads it, so a key git refuses is
/// Failed with git's words.
pub(crate) fn git_config_origin(
    policy: GitEnvPolicy,
    dir: &Path,
    key: &str,
) -> Result<Option<ConfigSetting>, VcsError> {
    if !is_config_key(key) {
        return Err(VcsError::Failed("not a config key".into()));
    }
    let args = ["config", "--show-scope", "--show-origin", "-z", "--get", key];
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    match git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded) {
        GitReply::Ok(out) => absolute_origin(policy, dir, &env, parse_config_origin(&out)?).map(Some),
        GitReply::Exit { status: Some(1), stderr, .. } if stderr.trim().is_empty() => Ok(None),
        other => Err(reply_error(other)),
    }
}

/// A relative origin joined to the top of `dir`'s working copy: `git rev-parse --show-toplevel` in `dir`, bounded,
/// with the first read's `env` and, like it, without `GIT_READ_CONFIG` (section 28: both reads run under the same
/// rules), its line read by `top_level_line`. Its exit 128 saying "this operation must be run in a work tree" (a bare
/// repository's top or a `.git` folder) or "not a git repository" (any case, as `reply_error` matches it: `dir` in no
/// repository, where a relative global or system file gives a relative origin) joins the origin to `dir` made absolute
/// instead; an empty line is Failed("empty answer"), and any other reply as `reply_error` reads it.
fn absolute_origin(
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
    setting: ConfigSetting,
) -> Result<ConfigSetting, VcsError> {
    if setting.origin.is_absolute() {
        return Ok(setting);
    }
    let base = match git_run_with_input(dir, &["rev-parse", "--show-toplevel"], policy, env, None, GitLimit::Bounded) {
        GitReply::Exit { status: Some(128), stderr, .. }
            if stderr.contains("this operation must be run in a work tree")
                || stderr.to_lowercase().contains("not a git repository") =>
        {
            std::path::absolute(dir).map_err(|err| VcsError::Failed(format!("{}: {err}", dir.display()).into()))?
        }
        reply => match top_level_line(&reply_bytes(reply)?) {
            line if line.is_empty() => return Err(reply_error(GitReply::Ok(Vec::new()))),
            line => PathBuf::from(line),
        },
    };
    Ok(ConfigSetting { origin: base.join(&setting.origin), ..setting })
}
