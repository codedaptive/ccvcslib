//! `Stop`: why a call under a `CallControl` was stopped before it answered.

/// What stopped a call: its deadline passed, or its cancellation handle was cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stop {
    /// The call's deadline, counted from the moment the method was called, passed before it answered.
    DeadlinePassed,
    /// The call's `CancelHandle` was cancelled before it answered.
    Cancelled,
}
