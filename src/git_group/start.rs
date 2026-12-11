//! `GitGroup::start`: setting a git's command up to start in its group.
//!
//! Uses `unsafe` on macOS and Linux for the signing run only: std has no safe way to start a child in a new session,
//! so `setsid` is called in the child between fork and exec (`CommandExt::pre_exec`).
//!
//! No sibling unit tests: `GitGroup`'s methods are tested together on macOS and Linux in `src/git_stop_tests.rs`; the
//! signing run's session in `tests/vcs/git_vcs_signed_commits.rs`.

use super::GitGroup;
use std::process::Command;

/// Windows' `CREATE_NO_WINDOW` process creation flag: the process starts with no console window.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

impl GitGroup {
    /// Sets `command` up to start its git in this group. With `session` (the signing run, section 27 step 5): on
    /// macOS and Linux in a new session, which it leads together with a new process group, so neither it nor its
    /// signer has a controlling terminal; never also `process_group(0)`, since a process that already leads a group
    /// cannot start a session. On Windows with no console window (`CREATE_NO_WINDOW`), the signing run's flag only.
    /// Otherwise, with `own`, on macOS and Linux as the leader of a new process group; else unchanged.
    pub(crate) fn start(&self, command: &mut Command) {
        #[cfg(unix)]
        if self.session {
            // SAFETY: the closure runs in the child between fork and exec, where only async-signal-safe calls are
            // allowed; `setsid` is one, takes no arguments and touches no memory, and `last_os_error` only reads
            // errno.
            unsafe {
                std::os::unix::process::CommandExt::pre_exec(command, || {
                    if libc::setsid() == -1 {
                        Err(std::io::Error::last_os_error())
                    } else {
                        Ok(())
                    }
                });
            }
        } else if self.own {
            std::os::unix::process::CommandExt::process_group(command, 0);
        }
        #[cfg(windows)]
        if self.session {
            std::os::windows::process::CommandExt::creation_flags(command, CREATE_NO_WINDOW);
        }
        #[cfg(not(any(unix, windows)))]
        let _ = command;
    }
}
