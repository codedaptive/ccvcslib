//! `git_limit_bounds`: the stall and cap a `GitLimit` gives `wait_bounded`, or none.

use super::git_limit::GitLimit;
use std::time::Duration;

/// How long a Bounded git call may stay stuck (waiting on something, not ready to run, using no CPU) before it is
/// taken as hung and stopped, counted from when git starts, after its slot is taken, so a wait for a slot is never a
/// stall. A tool call waits on these, and a hung git must not hold it indefinitely (the
/// fork bounds the git calls these reproduce at 5 to 60 s of wall time, by call; 10 s of no progress is a hung git,
/// and leaves room for a kernel wait under extreme load). A BoundedWrite call has no stall limit.
const GIT_STALL: Duration = Duration::from_secs(10);

/// Bound on a git call that keeps working: generous, since a starved machine (a test run reniced under a
/// full load) can stretch a 30 ms `rev-parse` to seconds, yet a git spinning in a loop still ends.
const GIT_CAP: Duration = Duration::from_secs(60);

/// `(stall, cap)` for a Bounded call (`GIT_STALL`, `GIT_CAP`) and a BoundedWrite one (`Duration::MAX`, so
/// `wait_bounded` never takes it as stuck, and `GIT_CAP`), both counted from when git starts, after its slot is taken;
/// None for an Unlimited one, which is waited for until it exits. In the crate's own tests only, a stall and cap set on
/// this thread in `SHORTENED_GIT_BOUNDS` replace `GIT_STALL` and `GIT_CAP`.
pub(crate) fn git_limit_bounds(limit: GitLimit) -> Option<(Duration, Duration)> {
    let (stall, cap) = (GIT_STALL, GIT_CAP);
    #[cfg(test)]
    let (stall, cap) = crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS.with(std::cell::Cell::get).unwrap_or((stall, cap));
    match limit {
        GitLimit::Bounded => Some((stall, cap)),
        GitLimit::BoundedWrite => Some((Duration::MAX, cap)),
        GitLimit::Unlimited => None,
    }
}
