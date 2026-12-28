use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitRun};
use std::path::Path;

pub(crate) fn staged_listing(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<u8>, VcsError> {
    reply_bytes(run.reply(&read_request(dir, &["ls-files", "-z", "-s", "-t", "--recurse-submodules"], policy))?)
        .or_else(|_| reply_bytes(run.reply(&read_request(dir, &["ls-files", "-z", "-s", "-t"], policy))?))
}
