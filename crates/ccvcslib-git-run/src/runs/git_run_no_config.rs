use crate::{git_run_with_input, RealGitFiles};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply, RunFolder};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG};
use std::path::Path;

pub fn git_run_no_config(
    policy: GitEnvPolicy,
    args: &[&str],
    input: Option<&[u8]>,
    env: &[(&str, Option<&str>)],
) -> Result<GitReply, VcsError> {
    let run = RunFolder::make(&RealGitFiles)?;
    let parent = run.path().parent().and_then(Path::to_str);
    let parent = parent.ok_or_else(|| VcsError::Failed("temporary folder is not UTF-8".into()))?;
    let own = [
        ("GIT_CEILING_DIRECTORIES", Some(parent)),
        ("GIT_CONFIG_NOSYSTEM", Some("1")),
        ("GIT_CONFIG_GLOBAL", Some("/dev/null")),
        ("GIT_CONFIG_PARAMETERS", None),
        ("GIT_CONFIG_COUNT", Some("0")),
        ("GIT_DIR", None),
        ("GIT_WORK_TREE", None),
        ("GIT_COMMON_DIR", None),
    ];
    let env = [GIT_ENV_STORED.as_slice(), &own, env].concat();
    let args = [GIT_READ_CONFIG.as_slice(), args].concat();
    Ok(git_run_with_input(run.path(), &args, policy, &env, input, GitLimit::Bounded))
}
