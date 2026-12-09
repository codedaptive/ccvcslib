//! `git_uncommitted_diff`: the exact bytes of a repository's tracked diff against its checked-out revision, with
//! file modes pinned on (question 21).
//!
//! No sibling unit tests: it runs git, which a unit test may not, and has no parse of its own; it is proved by the
//! integration test in `tests/vcs/git_vcs_runner_reads.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_read_env::GIT_READ_ENV;
use super::git_tracked_diff::git_tracked_diff;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `core.fileMode=true` makes a chmod show even where the repository's own configuration turned file modes off:
/// Tensile's runners compare the bytes across machines, so a mode change must show on every one of them.
const FILE_MODE_PIN: [&str; 2] = ["-c", "core.fileMode=true"];

/// `git_tracked_diff` with `GIT_ENV_STORED` and `GIT_READ_ENV` as every run's per-run variables and `FILE_MODE_PIN`
/// added to the diff's pins. Answers what Tensile's runners ask git for a repository's tracked changes against its
/// base revision.
pub(crate) fn git_uncommitted_diff(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<u8>, VcsError> {
    git_tracked_diff(policy, dir, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), &FILE_MODE_PIN)
}
