use crate::git_request;
use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, GIT_READ_ENV};
use std::path::Path;

pub(crate) fn read_request(dir: &Path, args: &[&str], policy: GitEnvPolicy) -> GitRequest {
    git_request(
        dir,
        &[GIT_READ_CONFIG.as_slice(), args].concat(),
        policy,
        &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(),
        None,
        GitLimit::Bounded,
    )
}
