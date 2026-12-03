//! `git_is_valid_ref_name`: whether a name is a well-formed full ref name.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git check-ref-format <name>` in `dir`: exit 0 is true, exit 1 (malformed) is false; any other reply is the error
/// `reply_error` reads from it. A name not starting with `refs/` is not a full ref name, and one holding a NUL is never
/// a ref name, so both are false without running git; check-ref-format takes no `--end-of-options`, and the `refs/`
/// check is what keeps a name starting with `-` from it. Bounded, with `GIT_READ_CONFIG`
/// (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub(crate) fn git_is_valid_ref_name(policy: GitEnvPolicy, dir: &Path, name: &str) -> Result<bool, VcsError> {
    if !name.starts_with("refs/") || name.contains('\0') {
        return Ok(false);
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["check-ref-format", name]].concat();
    match git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded) {
        GitReply::Ok(_) => Ok(true),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
