//! The rule `wait_bounded` applies to each look at a running git: working, or stuck.

use super::ChildActivity;

/// Whether a child read as `seen` is working, given the CPU time `cpu_before` of the previous look (None on the
/// first). Working means a thread of it is running or ready to run, or its CPU time grew since the last look. A
/// reading that could not be taken (`seen` None: no reading on this platform, or the kernel would not describe the
/// process) is working: a child is never taken as stuck on what is unknown.
pub(crate) fn child_is_working(seen: Option<ChildActivity>, cpu_before: Option<u64>) -> bool {
    seen.is_none_or(|a| a.runnable || cpu_before.is_some_and(|before| a.cpu > before))
}
