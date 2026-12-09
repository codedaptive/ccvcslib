//! `git_uncommitted_diff_as_stored`: the exact bytes of a repository's tracked diff against its checked-out
//! revision, with file modes as the repository's own configuration sets them (question 88).
//!
//! No sibling unit tests: it runs git, which a unit test may not, and has no parse of its own; it is proved by the
//! integration test in `tests/vcs/git_vcs_uncommitted_diff_as_stored.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_read_env::GIT_READ_ENV;
use super::git_tracked_diff::git_tracked_diff;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git_tracked_diff` with no `-c` pin of its own, so the `core.fileMode` git uses in `dir` decides whether a change
/// of the executable bit alone shows. Every run gives `GIT_ENV_STORED` with `GIT_READ_ENV`: the spec's section 1,
/// rule 9 has every question from 31 on read objects as stored, never as a replace ref or a graft shows them.
pub(crate) fn git_uncommitted_diff_as_stored(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<u8>, VcsError> {
    git_tracked_diff(policy, dir, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), &[])
}
