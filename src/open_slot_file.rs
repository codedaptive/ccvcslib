//! `open_slot_file`: a slot file (one of the N, or a nested one) opened for locking, when it is the user's own.
//!
//! No sibling unit tests: it makes and opens real files, which a unit test may not; the check of the open handle is
//! `is_private_slot_file`'s, tested in `src/is_private_slot_file_tests.rs`, and its ZITs are
//! `an_unusable_slot_file_runs_the_call_in_the_in_process_limit` and
//! `a_hook_inside_a_write_asks_a_question_without_waiting` in `tests/vcs/git_vcs_process_cap.rs`.
//!
//! It has one `unsafe` call, `libc::getuid` on macOS and Linux: the user's numeric id, the owner each slot file is
//! checked against, which the standard library does not expose.

use std::fs::{File, OpenOptions};
use std::path::Path;

/// Opens the slot file at `path` for locking, made if missing and never emptied (its contents are never used). Rust
/// opens every file close-on-exec, so the git started next never inherits this descriptor: only this process holds
/// the lock, and a git's own children cannot keep the slot held after it exits. On macOS and Linux it is made
/// owner-only and opened without following a link (`O_NOFOLLOW`: a link at the slot's name fails the open, so nothing
/// is made or locked through it), then checked on the open handle by `is_private_slot_file`, so the file checked is
/// the file locked; None when it cannot be opened or is not the user's own.
#[cfg(unix)]
pub(crate) fn open_slot_file(path: &Path) -> Option<File> {
    use super::is_private_slot_file::is_private_slot_file;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .ok()?;
    let found = file.metadata().ok()?;
    // SAFETY: getuid takes no arguments, touches no memory and cannot fail.
    let uid = unsafe { libc::getuid() };
    is_private_slot_file(uid, found.file_type().is_file(), found.uid(), found.mode(), found.nlink()).then_some(file)
}

/// Opens the slot file at `path` for locking, made if missing and never emptied (its contents are never used). Rust
/// opens every file close-on-exec, so the git started next never inherits this descriptor. None when it cannot be
/// opened.
#[cfg(not(unix))]
pub(crate) fn open_slot_file(path: &Path) -> Option<File> {
    OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).ok()
}
