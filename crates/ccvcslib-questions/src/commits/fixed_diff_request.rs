use crate::git_request;
use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, GIT_READ_ENV};
use std::path::Path;

const FIXED_CONFIG: [&str; 10] = [
    "-c",
    "core.quotePath=true",
    "-c",
    "core.attributesFile=/dev/null",
    "-c",
    "diff.suppressBlankEmpty=false",
    "-c",
    "core.bigFileThreshold=512m",
    "-c",
    "advice.graftFileDeprecated=false",
];

const FIXED_ENV: [(&str, Option<&str>); 3] =
    [("GIT_DIFF_OPTS", Some("")), ("GIT_CONFIG_COUNT", Some("0")), ("GIT_ATTR_NOSYSTEM", Some("1"))];

pub(crate) fn fixed_diff_request(
    dir: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
) -> GitRequest {
    git_request(
        dir,
        &[FIXED_CONFIG.as_slice(), GIT_READ_CONFIG.as_slice(), args].concat(),
        policy,
        &[FIXED_ENV.as_slice(), GIT_ENV_STORED.as_slice(), &GIT_READ_ENV, env].concat(),
        input,
        GitLimit::Bounded,
    )
}
