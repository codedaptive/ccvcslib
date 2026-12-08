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
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tells apart the private indexes of one process's calls made in the same nanosecond.
static FILL_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Fills `dir` whole, `index` being the path of its index file (its parent is the working copy's own git dir),
/// made absolute against the process's cwd so the private index and the lock are taken at absolute paths. Two
/// runs in `dir`, each with no time limit and `GIT_ENV_STORED` plus a private index: `GIT_INDEX_FILE` set to
/// `ccvcslib-fill-<pid>-<nanos>-<count>.index` beside `index`, a name git reads as nothing of its own, and
/// `core.splitIndex=false` as environment config, so git writes that index whole and no `sharedindex.*` base lands
/// in the git dir. The file is not created first: git reads an absent index file as an empty index, while an empty
/// file is a corrupt one. `read-tree --reset --no-sparse-checkout HEAD` sets the private index to HEAD's tree with no
/// skip-worktree bit, then `checkout-index -a -f -u --ignore-skip-worktree-bits` writes every file and its stat
/// data. Hooks run as git runs them. No lock of `dir`'s is held during either run, so a stop there names none.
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
    let env = [
        GIT_ENV_STORED.as_slice(),
        &[
            ("GIT_INDEX_FILE", Some(path)),
            ("GIT_CONFIG_COUNT", Some("1")),
            ("GIT_CONFIG_KEY_0", Some("core.splitIndex")),
            ("GIT_CONFIG_VALUE_0", Some("false")),
        ],
    ]
    .concat();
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

/// `path` with `.lock` added to its file name, as git names a file's lock.
fn with_lock_suffix(path: &Path) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(".lock");
    PathBuf::from(name)
}

/// The private index file's path; dropping it removes the file and its `.lock` when present.
struct PrivateIndex(PathBuf);

impl PrivateIndex {
    /// A path in `index`'s folder that does not exist yet, unique to this call.
    fn beside(index: &Path) -> PrivateIndex {
        let folder = index.parent().unwrap_or(Path::new("."));
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
        loop {
            let count = FILL_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = folder.join(format!("ccvcslib-fill-{}-{nanos}-{count}.index", std::process::id()));
            if path.symlink_metadata().is_err() {
                return PrivateIndex(path);
            }
        }
    }
}

impl Drop for PrivateIndex {
    fn drop(&mut self) {
        // Either may be absent (never written, or already installed); there is nothing to do then.
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_file(with_lock_suffix(&self.0));
    }
}
