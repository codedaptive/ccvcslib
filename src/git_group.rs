//! `GitGroup`: the group one git runs in, so a stopped call stops the git with every process it started.
//!
//! No sibling unit tests: what it does is set on a real process, which a unit test may not start; its ZITs are
//! `git_stop_integration`'s in `src/git_stop_tests.rs`.

#[cfg(windows)]
use super::windows_job::WindowsJob;
use std::process::{Child, Command};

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

impl GitGroup {
    /// A group not yet joined; `own` says whether the git is to get a group of its own.
    pub(crate) fn new(own: bool) -> GitGroup {
        GitGroup {
            own,
            #[cfg(unix)]
            leader: None,
            #[cfg(windows)]
            job: None,
        }
    }

    /// Sets `command` up to start its git in this group: on macOS and Linux, with `own`, as the leader of a new
    /// process group; otherwise unchanged.
    pub(crate) fn start(&self, command: &mut Command) {
        #[cfg(unix)]
        if self.own {
            std::os::unix::process::CommandExt::process_group(command, 0);
        }
        #[cfg(not(unix))]
        let _ = command;
    }

    /// Records the group `child`, just started from `start`'s command, runs in: with `own`, on macOS and Linux its
    /// own pid as the group's leader, on Windows a job object made around it (`WindowsJob::around`, None when one
    /// cannot be made, and the git is then stopped alone).
    pub(crate) fn join(&mut self, child: &Child) {
        if !self.own {
            return;
        }
        #[cfg(unix)]
        {
            self.leader = Some(child.id());
        }
        #[cfg(windows)]
        {
            self.job = WindowsJob::around(child);
        }
    }
}
