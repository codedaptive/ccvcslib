use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitRun};
use ccvcslib_text::listed_entries;
use std::path::{Path, PathBuf};

pub fn git_ignored_folders(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let args = ["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"];
    listed_entries(&reply_bytes(run.reply(&read_request(dir, &args, policy))?)?)
}
