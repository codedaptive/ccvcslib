use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_run_api::GitReply;
use crate::git_run_with_input;
use ccvcslib_data::GitEnvPolicy;
use std::path::Path;

pub fn git_run(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    git_run_with_input(cwd, &[GIT_READ_CONFIG.as_slice(), args].concat(), policy, &env, None, GitLimit::Bounded)
}
