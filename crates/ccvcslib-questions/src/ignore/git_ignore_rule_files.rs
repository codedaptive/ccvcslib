use crate::read_request;
use ccvcslib_run_api::{GitFiles, GitRun};
use ccvcslib_text::info_exclude_file;
use ccvcslib_text::rule_files_in_order;
use crate::{read_dot_git_entry, rule_files_reply};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

pub fn git_ignore_rule_files(run: &impl GitRun, files: &impl GitFiles, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let exclude = info_exclude_file(dir, read_dot_git_entry(files, dir));
    let reply = run.reply(&read_request(dir, &["config", "--get", "core.excludesFile"], policy))?;
    rule_files_in_order(exclude, rule_files_reply(reply, files.home().as_deref()))
}
