//! `git_slot_folder`: where the slot files of one user live.

use std::path::{Path, PathBuf};

/// The slot folder under `temp_dir`: named with `uid` on macOS and Linux, whose temporary folder every user can share,
/// so each user has a folder of their own; without one on Windows (`uid` None), whose temporary folder is the user's.
pub(crate) fn git_slot_folder(temp_dir: &Path, uid: Option<u32>) -> PathBuf {
    match uid {
        Some(uid) => temp_dir.join(format!("ccvcslib-git-slots-{uid}")),
        None => temp_dir.join("ccvcslib-git-slots"),
    }
}
