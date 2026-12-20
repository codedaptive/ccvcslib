//! `git_untracked_entries`: the untracked, not-ignored entries under a folder, relative to it, bytes kept.
//!
//! No sibling unit tests: it runs git, which a unit test may not. Its parse (`parse_untracked_entries`) has its own;
//! it is proved by the integration test in `tests/vcs/git_vcs_build_reads.rs`.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::parse_untracked_entries;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git ls-files -z -o --exclude-standard` in `dir`, read by `parse_untracked_entries`: with no pathspec git lists
/// only under `dir`, paths relative to it, in its own order; a nested repository is one entry ending in `/`. `-z`
/// keeps each name's bytes unquoted. Not `git_files`' untracked list, which decodes names lossily. One git call
/// with no time limit, since a listing stopped under load would leave a build id that hashes it unknown; with
/// `GIT_READ_CONFIG` before `ls-files`, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub fn git_untracked_entries(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-z", "-o", "--exclude-standard"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    parse_untracked_entries(&reply_bytes(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Unlimited))?)
}
