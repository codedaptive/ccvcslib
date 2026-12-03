//! `GitSlot`: what one git process holds under the cap on git processes, and the token naming it.
//!
//! No sibling unit tests: it is plain data whose only behaviour is the lock or the place it holds, which only real
//! files, threads and processes show; its ZITs are `the_cap_holds_at_n_across_processes` and
//! `hook_runs_hold_the_slot_named_in_their_environment` in `tests/vcs/git_vcs_process_cap.rs`.

use super::git_group::GitGroup;
use super::git_slot_held::GitSlotHeld;
use std::ffi::OsString;

/// One git's slot (`take_git_slot`): `held` is the locked slot file or the in-process place, and `token` the value
/// the git gets in `GIT_SLOT_VAR`: the slot file's absolute path, or `in-process`; `group` is the group the git runs
/// in, which a stop signals or ends (`git_stop`). Dropping it frees what it holds.
pub(crate) struct GitSlot {
    #[expect(dead_code, reason = "held only for what dropping it frees; it is never read")]
    pub(crate) held: GitSlotHeld,
    pub(crate) token: OsString,
    pub(crate) group: GitGroup,
}
