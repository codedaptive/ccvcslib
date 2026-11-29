//! `git_series_comparison`: git's range-diff of two series of commits, as text for a reviewer.

use super::git_run_fixed_diff::git_run_fixed_diff;
use super::is_full_revision_id::is_full_revision_id;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, SeriesRange, VcsError};
use std::path::Path;

/// `git_run_fixed_diff` with `range-diff --no-color --end-of-options <old.base>..<old.tip> <new.base>..<new.tip>`
/// in `dir` and no variables of its own: git passes the fixed config and environment on to the log range-diff runs,
/// and with no one commit to read attributes from it sets no `GIT_ATTR_SOURCE`. Read with `reply_text`, so bytes that
/// are not UTF-8 come back as U+FFFD. All four ids must be full ids (`is_full_revision_id`), else Failed("not a
/// revision id") before git runs. An unknown commit is git's own failure, Failed with its code. Bounded.
pub(crate) fn git_series_comparison(
    policy: GitEnvPolicy,
    dir: &Path,
    old: SeriesRange,
    new: SeriesRange,
) -> Result<String, VcsError> {
    if ![&old.base, &old.tip, &new.base, &new.tip].iter().all(|id| is_full_revision_id(&id.0)) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let old_range = format!("{}..{}", old.base.0, old.tip.0);
    let new_range = format!("{}..{}", new.base.0, new.tip.0);
    reply_text(git_run_fixed_diff(
        dir,
        &["range-diff", "--no-color", "--end-of-options", &old_range, &new_range],
        policy,
        &[],
        None,
    ))
}
