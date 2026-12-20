//! `git_file_kind_settings`: the values of `core.fileMode` and `core.symlinks` git uses in a folder (question 87).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its parser (`read_file_kind_settings`) has its own;
//! it is proved by tests/vcs/git_vcs_file_kind_settings.rs.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_run_api::GitReply;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::read_file_kind_settings;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{FileKindSettings, GitEnvPolicy, VcsError};
use std::path::Path;

/// `git config -z --type=bool --get-regexp ^core\.(filemode|symlinks)$` in `dir`, read by `read_file_kind_settings`:
/// the last record per key decides, a key with no record gets git's default. Exit 1 (no key matched) is both
/// defaults; any other reply as `reply_error` reads it, so a value git cannot read as a boolean (exit 128) is Failed
/// with git's words. Bounded, with `GIT_READ_CONFIG` before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub fn git_file_kind_settings(policy: GitEnvPolicy, dir: &Path) -> Result<FileKindSettings, VcsError> {
    let command = ["config", "-z", "--type=bool", "--get-regexp", "^core\\.(filemode|symlinks)$"];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    match git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded) {
        GitReply::Ok(out) => read_file_kind_settings(&out),
        GitReply::Exit { status: Some(1), .. } => read_file_kind_settings(b""),
        other => Err(reply_error(other)),
    }
}
