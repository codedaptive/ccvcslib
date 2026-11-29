//! `git_set_index`: question 61, a working copy's index set to a tree with its files untouched.
//! Its answers before git runs are covered by git_set_index_tests.rs; what git writes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_set_index_file::git_set_index_file;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Sets `dir`'s own index to `tree`, its files untouched: `git_set_index_file` with `GIT_ENV_STORED` and no git
/// options, so the repository's hooks (a post-index-change hook among them) run as git finds them.
pub(crate) fn git_set_index(policy: GitEnvPolicy, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
    git_set_index_file(policy, dir, tree, &GIT_ENV_STORED, &[])
}
