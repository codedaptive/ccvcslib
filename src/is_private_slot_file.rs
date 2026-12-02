//! `is_private_slot_file`: whether a slot file on macOS or Linux is this user's alone, from what was read of its open
//! handle.

/// True only when the slot file is a regular file (`is_file`), owned by `uid` (`owner`), open to no one else (`mode`
/// has no group or other permission bit) and has one link (`nlink`). Read from the handle that is then locked, so the
/// file checked is the file locked (spec 6.5). Anything else is not the user's own: a hard link (more than one link)
/// shares its lock with a file elsewhere that another name can reach, a FIFO or other non-regular file is not a lock
/// file, and a file others can open can have its lock held by them.
pub(crate) fn is_private_slot_file(uid: u32, is_file: bool, owner: u32, mode: u32, nlink: u64) -> bool {
    is_file && owner == uid && mode & 0o077 == 0 && nlink == 1
}
