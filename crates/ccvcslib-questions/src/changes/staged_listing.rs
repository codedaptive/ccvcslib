use ccvcslib_run_api::GitRun;
use crate::read_request;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

pub(crate) fn staged_listing(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<String, VcsError> {
    reply_text(run.reply(&read_request(dir, &["ls-files", "-z", "-s", "-t", "--recurse-submodules"], policy))?)
        .or_else(|_| reply_text(run.reply(&read_request(dir, &["ls-files", "-z", "-s", "-t"], policy))?))
}
