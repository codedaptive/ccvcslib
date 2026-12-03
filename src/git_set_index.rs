//! `git_set_index`: question 61, a working copy's index set to a tree with its files untouched.
//! Its answers before git runs are covered by git_set_index_tests.rs; what git writes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_set_index_file::git_set_index_file;
use super::locks_left_after::locks_left_after;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Sets `dir`'s own index to `tree`, its files untouched: `git_set_index_file` with `GIT_ENV_STORED` and no git
/// options, so the repository's hooks (a post-index-change hook among them) run as git finds them. A `tree` that is
/// not a full id (`check_full_revision_id`) is refused before any run.
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` when the call is stopped; the
/// span covers every run of `git_set_index_file`. Two of them write the index, `read-tree --reset` and, on a partial
/// copy with an entry outside the cone whose file is absent, `update-index`; the rest write nothing (the `cat-file`
/// tree check, the config read and, on a partial copy, `rev-parse --show-cdup`, `ls-files` and `sparse-checkout
/// check-rules`), so a lock another git takes during them could be named. The window is narrow; the span stays here
/// because `git_set_index_file` also sets commit_with_hooks' private index.
pub(crate) fn git_set_index(policy: GitEnvPolicy, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
    check_full_revision_id(tree)?;
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    locks_left_after(&locks, || git_set_index_file(policy, dir, tree, &GIT_ENV_STORED, &[]))
}
