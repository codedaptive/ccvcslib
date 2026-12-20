//! `git_is_ancestor`: whether one commit is reachable from another.

use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_run_api::GitReply;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git merge-base --is-ancestor --end-of-options <a> <b>` in `dir`: true when git exits 0 (`a` is reachable from `b`,
/// `a == b` included), false when it exits 1, and any other reply as `reply_error` reads it, so an unknown commit (git
/// exits 128) is Failed with its code, never false. Both must be full ids (`is_full_revision_id`), else Failed("not a
/// revision id") before git runs. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`, so the ancestry is the stored one.
pub fn git_is_ancestor(policy: GitEnvPolicy, dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError> {
    check_full_revision_id(a)?;
    check_full_revision_id(b)?;
    let command = ["merge-base", "--is-ancestor", "--end-of-options", &a.0, &b.0];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    match git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded) {
        GitReply::Ok(_) => Ok(true),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
