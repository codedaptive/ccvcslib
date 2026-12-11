//! `join_given_up`: whether a run's join that answered no value (`join_before`) was given up, rather than its thread
//! having panicked, for `git_run_child` and `git_joined_read`.
//!
//! Its tests are in `src/join_given_up_tests.rs`.

use super::call_scope::CallScope;
use std::time::Instant;

/// True when `CallScope::check` finds the call armed on this thread stopped, or `until` is Some and has come.
pub(crate) fn join_given_up(until: Option<Instant>) -> bool {
    CallScope::check().is_some() || until.is_some_and(|until| Instant::now() >= until)
}
