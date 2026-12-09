//! `git_untracked_entries`: the untracked, not-ignored entries under a folder, relative to it, bytes kept.
//!
//! No sibling unit tests: it runs git, which a unit test may not. Its parse (`parse_untracked_entries`) has its own;
//! it is proved by the integration test in `tests/vcs/git_vcs_build_reads.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_untracked_entries::parse_untracked_entries;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git ls-files -z -o --exclude-standard` in `dir`, read by `parse_untracked_entries`: with no pathspec git lists
/// only under `dir`, paths relative to it, in its own order; a nested repository is one entry ending in `/`. `-z`
/// keeps each name's bytes unquoted. Not `git_files`' untracked list, which decodes names lossily. One git call
/// with no time limit, since a listing stopped under load would leave a build id that hashes it unknown; with
/// `GIT_READ_CONFIG` before `ls-files`, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub(crate) fn git_untracked_entries(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-z", "-o", "--exclude-standard"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    parse_untracked_entries(&reply_bytes(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Unlimited))?)
}
