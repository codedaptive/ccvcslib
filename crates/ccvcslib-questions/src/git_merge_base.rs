//! `git_merge_base`: the best common ancestor of two given commits.

use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use super::optional_revision_reply::optional_revision_reply;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git merge-base --end-of-options <a> <b>` in `dir`, read by `optional_revision_reply`: the best common ancestor,
/// None when the two share no history (git exits 1). Both must be full ids (`is_full_revision_id`), else Failed("not a
/// revision id") before git runs. An unknown commit is git's own failure (exit 128), Failed with its code. Bounded,
/// with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and
/// `GIT_READ_ENV`, so the ancestry is the stored one.
pub fn git_merge_base(
    policy: GitEnvPolicy,
    dir: &Path,
    a: &Revision,
    b: &Revision,
) -> Result<Option<Revision>, VcsError> {
    check_full_revision_id(a)?;
    check_full_revision_id(b)?;
    let args = [GIT_READ_CONFIG.as_slice(), &["merge-base", "--end-of-options", &a.0, &b.0]].concat();
    optional_revision_reply(git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded))
}
