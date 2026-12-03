//! `GitVcsUnder::run`: one call of a `GitVcsUnder` under its control, and the one place a stop becomes an answer.

use super::call_scope::CallScope;
use super::{GitVcs, GitVcsUnder, VcsError};

impl GitVcsUnder {
    /// Arms this thread with the control for `call`, then answers: `Stopped` without calling it when the control
    /// already stops (a zero deadline, a cancelled handle), so nothing runs; otherwise `call`'s answer, unless a check
    /// recorded a stop while it ran, which answers `Stopped` whatever `call` answered. A stop found only after `call`
    /// answered answers `Stopped` too, except over a `Failed` from a call that stopped a git after a failed wait
    /// (`CallScope::failed_wait`), which keeps that Failed. A `Stopped`'s `locks_left` are the lock paths the call's runs
    /// noted on the scope (`CallScope::note_locks_left`), and empty when nothing ran. The scope is dropped on return, restoring the call
    /// armed before.
    pub(crate) fn run<T>(&self, call: impl FnOnce(&GitVcs) -> Result<T, VcsError>) -> Result<T, VcsError> {
        let scope = CallScope::enter(&self.control);
        if let Some(stop) = CallScope::check() {
            return Err(VcsError::Stopped { stop, locks_left: Vec::new() });
        }
        let answer = call(&self.vcs);
        let during = CallScope::stopped();
        // A stop that came after the call's last own check still stops it, unless the call answered Failed after
        // stopping a git whose wait failed: the deadline may pass while that git is being killed, and the call keeps
        // its Failed. Read here, before the scope drops.
        let failed_wait = CallScope::failed_wait();
        let after = CallScope::check();
        match (during, after, answer) {
            (None, _, failed @ Err(VcsError::Failed(_))) if failed_wait => failed,
            (Some(stop), _, _) | (None, Some(stop), _) => Err(VcsError::Stopped { stop, locks_left: scope.locks_left() }),
            (None, None, answer) => answer,
        }
    }
}
