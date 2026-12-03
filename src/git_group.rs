//! `GitGroup`: the group one git runs in, so a stopped call stops the git with every process it started.
//!
//! No sibling unit tests: what it does is set on a real process, which a unit test may not start; its ZITs are
//! `git_stop_integration`'s in `src/git_stop_tests.rs` on macOS and Linux, and `git_stop_windows_integration`'s in
//! `src/git_stop_windows_tests.rs` on Windows; on Windows the stopped calls of `stage_all_windows_names_index_lock` and
//! `move_refs_windows_names_git_lock` in `tests/vcs/git_vcs_under_locks.rs` run through it too. Each method sits in
//! its own child module in `git_group/`.

#[cfg(windows)]
use super::windows_job::WindowsJob;

mod join;
mod new;
mod start;

/// Whether one git gets a group of its own, and that group once the git is started: on macOS and Linux the process
/// group the git leads (`leader`, its pid), on Windows the job object it runs in (`job`). `own` is decided by
/// `take_git_slot`: true only when this process inherited no slot token and the call armed on this thread has a
/// deadline or a handle (`CallScope::armed`). A call with neither starts its git as before, in this process's group,
/// so no git lands in a background group where reading the terminal would stop it; and a hook's own questions stay in
/// the parent git's group, so the parent's stop reaches them.
pub(crate) struct GitGroup {
    pub(crate) own: bool,
    #[cfg(unix)]
    pub(crate) leader: Option<u32>,
    #[cfg(windows)]
    pub(crate) job: Option<WindowsJob>,
}
