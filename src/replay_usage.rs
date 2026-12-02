//! `ReplayUsage`: what this git's `replay -h` said about its replay command.
//!
//! No sibling unit tests: it is plain data with no logic; `read_replay_usage_tests.rs` reads each variant.

/// Whether git has a replay command, and whether that command takes `--ref-action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplayUsage {
    /// git has no replay command.
    Missing,
    /// git has one; `ref_action` is whether its usage names `--ref-action` (older replays lack the option and print
    /// the ref updates by default).
    Present { ref_action: bool },
}
