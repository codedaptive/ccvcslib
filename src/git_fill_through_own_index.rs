//! `git_fill_through_own_index`: every file of a working copy's checked-out revision written through a private
//! index, which becomes the copy's index only once every file is on disk.
//!
//! No sibling unit tests: it runs git and writes real files, which a unit test may not; its ZITs are
//! `sparse_off_fills_a_copy_without_an_index` and its `_from_a_relative_dir` sibling in
//! tests/vcs/git_vcs_sparse_off.rs, and
//! `sparse_off_repeat_after_stopped_fill_writes_every_file` in tests/vcs/git_vcs_under_locks.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::index_env_pairs::index_env_pairs;
use super::private_index::PrivateIndex;
use super::reply_bytes::reply_bytes;
use super::with_lock_suffix::with_lock_suffix;
use super::{GitEnvPolicy, VcsError};
use std::fs::{self, OpenOptions};
use std::path::Path;

/// Fills `dir` whole, `index` being the path of its index file (its parent is the working copy's own git dir),
/// made absolute against the process's cwd so the private index and the lock are taken at absolute paths. Two
/// runs in `dir`, each with no time limit and `GIT_ENV_STORED` plus a private index: `GIT_INDEX_FILE` set to
/// `ccvcslib-fill-<pid>-<nanos>-<count>.index` beside `index`, a name git reads as nothing of its own, and
/// `core.splitIndex=false` as environment config, so git writes that index whole and no `sharedindex.*` base lands
/// in the git dir (those private-index pairs are `index_env_pairs`'). The file is not created first: git reads an
/// absent index file as an empty index, while an empty file is a corrupt one. `read-tree --reset
/// --no-sparse-checkout HEAD` sets the private index to HEAD's tree with no skip-worktree bit, then `checkout-index
/// -a -f -u --ignore-skip-worktree-bits` writes every file and its stat data. Hooks run as git runs them. No lock
/// of `dir`'s is held during either run, so a stop there names none.
/// Only after both succeed is the private index put in place under `index.lock`: `<index>.lock` is created
/// exclusively (Failed naming it when it exists: another git holds the index lock, and it is left as it is), the
/// private file is renamed onto it, then the lock onto `index`; a failed rename removes the lock this call made and
/// is Failed. So a call stopped or refused during the fill leaves no index, and the next call fills again. The
/// private file and its `.lock` are removed on every return. A private path that is not UTF-8 is Failed, since a
/// run's env takes it as text. git's refusal is `reply_bytes`'.
pub(crate) fn git_fill_through_own_index(policy: GitEnvPolicy, dir: &Path, index: &Path) -> Result<(), VcsError> {
    let index = std::path::absolute(index)
        .map_err(|error| VcsError::Failed(format!("cannot make {} absolute: {error}", index.display()).into()))?;
    let private = PrivateIndex::beside(&index);
    let Some(path) = private.0.to_str() else {
        return Err(VcsError::Failed(format!("private index path is not UTF-8: {}", private.0.display()).into()));
    };
    let env = [GIT_ENV_STORED.as_slice(), &index_env_pairs(path)].concat();
    let run = |args: &[&str]| reply_bytes(git_run_with_input(dir, args, policy, &env, None, GitLimit::Unlimited));
    run(&["read-tree", "--reset", "--no-sparse-checkout", "HEAD"])?;
    run(&["checkout-index", "-a", "-f", "-u", "--ignore-skip-worktree-bits"])?;
    install(&private.0, &index)
}

/// Puts `private` in place as `index` under `<index>.lock`, taken exclusively as git takes it.
fn install(private: &Path, index: &Path) -> Result<(), VcsError> {
    let lock = with_lock_suffix(index);
    if let Err(error) = OpenOptions::new().write(true).create_new(true).open(&lock) {
        return Err(VcsError::Failed(match error.kind() {
            std::io::ErrorKind::AlreadyExists => format!("{} exists: another git holds the index lock", lock.display()),
            _ => format!("{}: {error}", lock.display()),
        }
        .into()));
    }
    fs::rename(private, &lock).and_then(|()| fs::rename(&lock, index)).map_err(|error| {
        let _ = fs::remove_file(&lock);
        VcsError::Failed(format!("installing {}: {error}", index.display()).into())
    })
}
