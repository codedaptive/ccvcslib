//! `git_changed_between`: the paths that differ between two commits.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::is_revision_id;
use ccvcslib_text::parse_name_status;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{ChangedPath, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git diff --name-status -z --no-renames <from> <to> --` in `dir`, read by `parse_name_status`: paths relative to the
/// working copy's root. Both revisions must be object ids (`is_revision_id`), checked before git runs, as
/// `git_revision_distance` does, so neither can reach git as an option or a revision expression. Bounded, with
/// `GIT_READ_CONFIG` before `diff`, and `GIT_ENV_STORED` and `GIT_READ_ENV`, so the two trees are the stored ones. No
/// Tensile call site today (R-24.5 names the question).
pub fn git_changed_between(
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
