//! `git_commit_details`: what one commit stores, read from the object itself.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::is_full_revision_id::is_full_revision_id;
use super::parse_commit_details::parse_commit_details;
use super::reply_bytes::reply_bytes;
use super::{CommitDetails, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// One `git cat-file --batch` in `dir` given `<commit>\n` on stdin, read by `parse_commit_details`. The batch gives the
/// stored object's bytes (no `.mailmap`, no log re-encoding, no date reformatting) and its type, so an id naming a tag
/// or tree is Failed("not a commit") rather than peeled. `commit` must be a full id (`is_full_revision_id`), else
/// Failed("not a revision id") before git runs. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`)
/// before the subcommand and `GIT_ENV_STORED`, so the object is the stored one, never a replace ref's or a graft's.
pub(crate) fn git_commit_details(policy: GitEnvPolicy, dir: &Path, commit: &Revision) -> Result<CommitDetails, VcsError> {
    if !is_full_revision_id(&commit.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let input = format!("{}\n", commit.0);
    let args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch"]].concat();
    let reply = git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, Some(input.as_bytes()), GitLimit::Bounded);
    parse_commit_details(&reply_bytes(reply)?, commit)
}
