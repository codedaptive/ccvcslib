//! `take_git_slot`: the slot a git about to start holds while it runs, under the cap on git processes.
//!
//! No sibling unit tests: it takes real locks on real files, which a unit test may not; the check of each slot file's
//! handle is `is_private_slot_file`'s, tested in `src/is_private_slot_file_tests.rs`, and its ZITs are
//! `the_cap_holds_at_n_across_processes`, `a_hook_inside_a_write_asks_a_question_without_waiting` and
//! `an_unusable_slot_file_runs_the_call_without_a_slot` in `tests/vcs/git_vcs_process_cap.rs`.
//!
//! It has one `unsafe` call, `libc::getuid` on macOS and Linux: the user's numeric id, the owner each slot file is
//! checked against, which the standard library does not expose.

use super::git_slot::GitSlot;
use super::git_slot_count::git_slot_count;
use super::git_slot_folder_usable::git_slot_folder_usable;
use super::git_slot_order::git_slot_order;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;
use std::sync::OnceLock;

/// The slot count, read once per process, so every git the process starts uses the same count.
static SLOT_COUNT: OnceLock<usize> = OnceLock::new();

/// A slot for one git: each slot file in `git_slot_order`'s order is tried once without waiting, and the first free
/// one is held; when all are held, the first in that order is waited for until it frees. No slot (held None), so the
/// git runs uncapped, when this process runs inside a git (`CCVCSLIB_IN_GIT` is set: a hook's questions must not wait
/// on the slot their parent git holds), the slot folder is unusable (`git_slot_folder_usable`), or a slot file cannot
/// be opened, is not the user's own (`open`) or cannot be locked: the cap must never be why a question gets no answer.
pub(crate) fn take_git_slot() -> GitSlot {
    if std::env::var_os("CCVCSLIB_IN_GIT").is_some() {
        return GitSlot { held: None };
    }
    let Some(folder) = git_slot_folder_usable() else {
        return GitSlot { held: None };
    };
    let count = *SLOT_COUNT.get_or_init(|| git_slot_count(std::thread::available_parallelism().ok()));
    let order = git_slot_order(std::process::id(), count);
    for &index in &order {
        let Some(file) = open(&folder, index) else {
            return GitSlot { held: None };
        };
        match file.try_lock() {
            Ok(()) => return GitSlot { held: Some(file) },
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(_)) => return GitSlot { held: None },
        }
    }
    let held = order.first().and_then(|&index| open(&folder, index)).filter(|file| file.lock().is_ok());
    GitSlot { held }
}

/// Opens `slot-<index>` in `folder` for locking, made if missing and never emptied (its contents are never used).
/// Rust opens every file close-on-exec, so the git started next never inherits this descriptor: only this process
/// holds the lock, and a git's own children cannot keep the slot held after it exits. On macOS and Linux it is made
/// owner-only and opened without following a link (`O_NOFOLLOW`: a link at the slot's name fails the open, so nothing
/// is made or locked through it), then checked on the open handle by `is_private_slot_file`, so the file checked is
/// the file locked; None when it is not the user's own. Used for every try and for the wait.
#[cfg(unix)]
fn open(folder: &Path, index: usize) -> Option<File> {
    use super::is_private_slot_file::is_private_slot_file;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(folder.join(format!("slot-{index}")))
        .ok()?;
    let found = file.metadata().ok()?;
    // SAFETY: getuid takes no arguments, touches no memory and cannot fail.
    let uid = unsafe { libc::getuid() };
    is_private_slot_file(uid, found.file_type().is_file(), found.uid(), found.mode(), found.nlink()).then_some(file)
}

/// Opens `slot-<index>` in `folder` for locking, made if missing and never emptied (its contents are never used).
/// Rust opens every file close-on-exec, so the git started next never inherits this descriptor.
#[cfg(not(unix))]
fn open(folder: &Path, index: usize) -> Option<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join(format!("slot-{index}")))
        .ok()
}
