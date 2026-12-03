//! `git_slot_folder_usable`: this user's slot folder, made if missing, when the cap can use it.
//!
//! No sibling unit tests: it makes and inspects a real folder, which a unit test may not; the decision on what it reads
//! is `is_private_slot_folder`'s, tested in `src/is_private_slot_folder_tests.rs`, and its ZITs are
//! `the_slot_folder_is_made_owner_only_under_the_uid_name`, `an_unusable_slot_folder_runs_the_call_in_the_in_process_limit`
//! and `unusable_folder_limits_threads_to_n_gits` in `tests/vcs/git_vcs_process_cap.rs`.
//!
//! It has one `unsafe` call, `libc::getuid` on macOS and Linux: the user's numeric id, which names the folder and is
//! the owner the folder is checked against, and which the standard library does not expose.

use super::git_slot_folder::git_slot_folder;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// `git_slot_folder` under `std::env::temp_dir()` for this user, made absolute (`std::path::absolute`, so the slot
/// tokens named from it are absolute paths), made if it is missing, or None when it cannot be used: no absolute path,
/// it cannot be made or read, or it is not a directory. On macOS and Linux it must also pass `is_private_slot_folder`,
/// read without following a link, so a link planted by another user is never used. None is not a failure: the caller
/// runs its git in the in-process limit, since the cap must never be why a question gets no answer.
pub(crate) fn git_slot_folder_usable() -> Option<PathBuf> {
    let folder = git_slot_folder(&std::path::absolute(std::env::temp_dir()).ok()?, uid());
    match make(&folder) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(_) => return None,
    }
    usable(&folder)?.then_some(folder)
}

#[cfg(unix)]
fn uid() -> Option<u32> {
    // SAFETY: getuid takes no arguments, touches no memory and cannot fail.
    Some(unsafe { libc::getuid() })
}

#[cfg(not(unix))]
fn uid() -> Option<u32> {
    None
}

/// Makes `folder` alone (never its parents: the temporary folder exists), owner-only on macOS and Linux, which keeps
/// other users out of it (`open_slot_file` still checks each slot file when it opens it).
#[cfg(unix)]
fn make(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o700).create(folder)
}

#[cfg(not(unix))]
fn make(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir(folder)
}

/// Whether `folder`, read without following a link, passes `is_private_slot_folder`; None when it cannot be read.
#[cfg(unix)]
fn usable(folder: &Path) -> Option<bool> {
    use super::is_private_slot_folder::is_private_slot_folder;
    use std::os::unix::fs::MetadataExt;
    let found = std::fs::symlink_metadata(folder).ok()?;
    Some(is_private_slot_folder(uid()?, found.file_type().is_dir(), found.uid(), found.mode()))
}

/// Whether `folder` is a directory; None when it cannot be read.
#[cfg(not(unix))]
fn usable(folder: &Path) -> Option<bool> {
    Some(std::fs::symlink_metadata(folder).ok()?.file_type().is_dir())
}
