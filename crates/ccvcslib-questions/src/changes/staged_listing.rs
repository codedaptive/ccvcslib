use super::account_gitlinks;
use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitRun};
use ccvcslib_text::parse_staged_entries;
use std::path::{Path, PathBuf};

pub(crate) fn staged_listing(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<(PathBuf, bool, bool)>, VcsError> {
    let request = read_request(dir, &["ls-files", "-z", "-s", "-t", "--recurse-submodules"], policy);
    let entries = parse_staged_entries(&reply_bytes(run.reply(&request)?)?)?;
    account_gitlinks(run, files, policy, dir, b"", &entries)?;
    Ok(entries)
}
