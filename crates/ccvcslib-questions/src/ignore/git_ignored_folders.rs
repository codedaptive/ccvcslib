use super::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_text::listed_entries;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

pub fn git_ignored_folders(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let args = ["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"];
    reply_text(run.reply(&read_request(policy, dir, &args))?).map(|text| listed_entries(&text))
}
