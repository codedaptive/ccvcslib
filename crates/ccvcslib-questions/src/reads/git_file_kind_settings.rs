use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::GitReply;
use ccvcslib_text::read_file_kind_settings;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{FileKindSettings, GitEnvPolicy, VcsError};
use std::path::Path;

/// `git config -z --type=bool --get-regexp ^core\.(filemode|symlinks)$` in `dir`, read by `read_file_kind_settings`:
/// the last record per key decides, a key with no record gets git's default. Exit 1 (no key matched) is both
/// defaults; any other reply as `reply_error` reads it, so a value git cannot read as a boolean (exit 128) is Failed
/// with git's words. Bounded, with `GIT_READ_CONFIG` before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub fn git_file_kind_settings(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<FileKindSettings, VcsError> {
    let args = ["config", "-z", "--type=bool", "--get-regexp", "^core\\.(filemode|symlinks)$"];
    match run.reply(&read_request(dir, &args, policy))? {
        GitReply::Ok(out) => read_file_kind_settings(&out),
        GitReply::Exit { status: Some(1), .. } => read_file_kind_settings(b""),
        other => Err(reply_error(other)),
    }
}
