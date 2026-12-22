use ccvcslib_run_api::GitRun;
use crate::read_request;
use ccvcslib_text::check_full_revision_id;
use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git merge-base --is-ancestor --end-of-options <a> <b>` in `dir`: true when git exits 0 (`a` is reachable from `b`,
/// `a == b` included), false when it exits 1, and any other reply as `reply_error` reads it, so an unknown commit (git
/// exits 128) is Failed with its code, never false. Both must be full ids (`is_full_revision_id`), else Failed("not a
/// revision id") before git runs. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`, so the ancestry is the stored one.
pub fn git_is_ancestor(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError> {
    check_full_revision_id(a)?;
    check_full_revision_id(b)?;
    let command = ["merge-base", "--is-ancestor", "--end-of-options", &a.0, &b.0];
    match run.reply(&read_request(dir, &command, policy))? {
        GitReply::Ok(_) => Ok(true),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
