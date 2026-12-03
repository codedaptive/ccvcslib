//! `read_git_slot_token`: the one decision on what an inherited `GIT_SLOT_VAR` value means.

use super::git_slot_in_process::GIT_SLOT_IN_PROCESS;
use super::git_slot_token::GitSlotToken;
use std::ffi::OsStr;
use std::path::Path;

/// What `value`, this process's inherited `GIT_SLOT_VAR` (None when absent), asks for, given `folder`, the user's slot
/// folder when it is usable (`git_slot_folder_usable`). Absent is `Fresh`. An absolute path whose parent is exactly
/// `folder` is `Nested` with the same name and `-1` appended, in `folder` (`<folder>/slot-3` gives
/// `<folder>/slot-3-1`). Every other value is `InProcess`: the `in-process` token itself, and any path that is
/// relative, outside `folder`, ends in `..`, or comes when there is no usable folder, since a file outside the user's
/// own slot folder is never locked and the call still never runs uncapped.
pub(crate) fn read_git_slot_token(value: Option<&OsStr>, folder: Option<&Path>) -> GitSlotToken {
    let Some(value) = value else {
        return GitSlotToken::Fresh;
    };
    let path = Path::new(value);
    let (Some(folder), Some(name)) = (folder, path.file_name()) else {
        return GitSlotToken::InProcess;
    };
    if value == GIT_SLOT_IN_PROCESS || !path.is_absolute() || path.parent() != Some(folder) {
        return GitSlotToken::InProcess;
    }
    let mut nested = name.to_os_string();
    nested.push("-1");
    GitSlotToken::Nested(folder.join(nested))
}
