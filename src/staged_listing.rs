//! `staged_listing`: a working copy's tracked entries with their status tags and modes.

use super::git_run::git_run;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git ls-files -z -s -t --recurse-submodules` in `dir`, and without `--recurse-submodules` when that fails (git
/// before 2.36 refuses the pair whatever the repository holds). `-t` puts a status tag and a space before each
/// entry's mode; `S` marks a skip-worktree entry. The error is the second call's. The retry is untested on current
/// git, where the first call succeeds.
pub(crate) fn staged_listing(policy: GitEnvPolicy, dir: &Path) -> Result<String, VcsError> {
    reply_text(git_run(dir, &["ls-files", "-z", "-s", "-t", "--recurse-submodules"], policy))
        .or_else(|_| reply_text(git_run(dir, &["ls-files", "-z", "-s", "-t"], policy)))
}
