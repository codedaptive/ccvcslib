//! `is_usable_remote`: whether a caller's remote name may be given to git.

use super::is_option_like::is_option_like;

/// False for an empty name (it names no remote), one `is_option_like` (git could read it as an option) and one
/// holding a NUL (it cannot pass through a process's arguments); true for any other name.
pub(crate) fn is_usable_remote(remote: &str) -> bool {
    !remote.is_empty() && !is_option_like(remote) && !remote.contains('\0')
}
