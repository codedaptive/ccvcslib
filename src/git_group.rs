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
/// deadline or a handle (`CallScope::armed`). A call with neither starts its git (the signing run apart) in this
/// process's group, so no git lands in a background group where reading the terminal would stop it; and a hook's own
/// questions stay in the parent git's group, so the parent's stop reaches them. `session` marks the signing run of
/// questions 90 and 91, which always gets a group of its own whatever `own` says, and is always stopped with it
/// (section 27, steps 5 and 6).
pub(crate) struct GitGroup {
    pub(crate) own: bool,
    /// Set by `git_spawn_sets` for the signing run only: on macOS and Linux it starts in a new session (`setsid`),
    /// whose process group it leads, so it and its signer have no controlling terminal; on Windows it starts with no
    /// console window and in a job object of its own. Its stop takes the whole group, armed call or not: at git's
    /// wait (`stop_git`), and when a signer holds a pipe past the run's limit after git exits (`git_run_joined`, which
    /// keeps the group after an unarmed call frees its slot).
    pub(crate) session: bool,
    #[cfg(unix)]
    pub(crate) leader: Option<u32>,
    #[cfg(windows)]
    pub(crate) job: Option<WindowsJob>,
}
