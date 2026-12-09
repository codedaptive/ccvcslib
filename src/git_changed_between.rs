//! `git_changed_between`: the paths that differ between two commits.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::is_revision_id::is_revision_id;
use super::parse_name_status::parse_name_status;
use super::reply_text::reply_text;
use super::{ChangedPath, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git diff --name-status -z --no-renames <from> <to> --` in `dir`, read by `parse_name_status`: paths relative to the
/// working copy's root. Both revisions must be object ids (`is_revision_id`), checked before git runs, as
/// `git_revision_distance` does, so neither can reach git as an option or a revision expression. Bounded, with
/// `GIT_READ_CONFIG` before `diff`, and `GIT_ENV_STORED` and `GIT_READ_ENV`, so the two trees are the stored ones. No
/// Tensile call site today (R-24.5 names the question).
pub(crate) fn git_changed_between(
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
) -> Result<Vec<ChangedPath>, VcsError> {
    if !is_revision_id(&from.0) || !is_revision_id(&to.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let diff = ["diff", "--name-status", "-z", "--no-renames", &from.0, &to.0, "--"];
    let args = [GIT_READ_CONFIG.as_slice(), &diff].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let reply = git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded);
    reply_text(reply).map(|output| parse_name_status(&output))
}
