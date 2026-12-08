//! `git_is_sparse`: whether a working copy leaves any tracked path out of its working tree (question 79).
//!
//! No sibling unit tests: it reads the filesystem and runs git, which a unit test may not; its reads
//! (`index_has_skip_worktree`, `repository_hash_length`) have their own; it is proved by tests/vcs/git_vcs_is_sparse.rs.

use super::common_dir::common_dir;
use super::dot_git_entry::DotGitEntry;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::gitdir_target::gitdir_target;
use super::index_has_skip_worktree::index_has_skip_worktree;
use super::read_dot_git_entry::read_dot_git_entry;
use super::reply_bytes::reply_bytes;
use super::repository_hash_length::repository_hash_length;
use super::{GitEnvPolicy, VcsError};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// True when `dir`'s index holds an entry marked skip-worktree. When `dir` has its own `.git` (a folder, or a pointer
/// file's `gitdir_target` joined to `dir`, as question 5 follows it), `<git dir>/index` is read with no git run: no
/// index file is false; the id length comes from the common dir's `config` (`<git dir>/commondir`, or the git dir
/// when there is none) and `index_has_skip_worktree` reads the file. Anything else that file path cannot answer (no
/// `.git` of its own, a file it cannot read, an index or config the readers do not handle) is answered by `git_read`.
pub(crate) fn git_is_sparse(policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let Some(git_dir) = own_git_dir(dir) else { return git_read(policy, dir) };
    match fs::read(git_dir.join("index")) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Ok(index) => file_answer(&git_dir, &index).map_or_else(|| git_read(policy, dir), Ok),
        Err(_) => git_read(policy, dir),
    }
}

/// `dir`'s own git dir: `dir/.git` for a folder, a pointer's target joined to `dir`; None otherwise.
fn own_git_dir(dir: &Path) -> Option<PathBuf> {
    match read_dot_git_entry(dir) {
        DotGitEntry::Folder => Some(dir.join(".git")),
        DotGitEntry::Pointer(text) => gitdir_target(&text).map(|target| dir.join(target)),
        DotGitEntry::Absent => None,
    }
}

/// The index file's answer, None when the common dir, its config or the index cannot be read here.
fn file_answer(git_dir: &Path, index: &[u8]) -> Option<bool> {
    let common = match fs::read(git_dir.join("commondir")) {
        Err(error) if error.kind() == ErrorKind::NotFound => git_dir.to_path_buf(),
        Ok(bytes) => common_dir(git_dir, &bytes)?,
        Err(_) => return None,
    };
    let hash_len = repository_hash_length(&fs::read(common.join("config")).ok()?)?;
    index_has_skip_worktree(index, hash_len)
}

/// One bounded `git ls-files -t -z -- :/` in `dir` (the whole index, from a sub-folder too): true when any record is
/// tagged `S`. `:/` is pathspec magic, so `GIT_LITERAL_PATHSPECS` is not set; `GIT_READ_CONFIG` goes before the
/// subcommand, with `GIT_ENV_STORED` and `GIT_READ_ENV`. A failing reply is its `reply_error`.
fn git_read(policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-t", "-z", "--", ":/"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let stdout = reply_bytes(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded))?;
    Ok(stdout.split(|&byte| byte == 0).any(|record| record.starts_with(b"S ")))
}
