//! `is_private_slot_folder`: whether a slot folder on macOS or Linux is this user's alone, from what was read of it.

/// True only when the slot folder is a directory (`folder_is_dir`), owned by `uid` (`folder_owner`), and open to no
/// one else: `folder_mode` has no group or other permission bit. Anything else is a folder the cap cannot use (spec
/// 6.5): one owned by another user, whose slots that user controls; one open to others, whose slot files another user
/// could open and lock; or a link, which the caller reads without following (`symlink_metadata`), so it reads as not a
/// directory and a link planted by another user is never followed into their folder.
pub(crate) fn is_private_slot_folder(uid: u32, folder_is_dir: bool, folder_owner: u32, folder_mode: u32) -> bool {
    folder_is_dir && folder_owner == uid && folder_mode & 0o077 == 0
}
