use ccvcslib_data::{CancelHandle, Stop};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::time::{Duration, Instant};

mod armed;
mod check;
mod drop;
mod enter;
mod failed_wait;
mod git_limits;
mod locks_left;
mod note_failed_wait;
mod note_locks_left;
mod stopped;

#[cfg(test)]
mod enter_tests;
#[cfg(test)]
mod git_limits_tests;

struct Armed {
    deadline_at: Option<Instant>,
    cancel: Option<CancelHandle>,
    git_limits: (Option<Duration>, Option<Duration>),
    stop: Option<Stop>,
    locks_left: Vec<PathBuf>,
    failed_wait: bool,
}

thread_local! {
    static ARMED: RefCell<Option<Armed>> = const { RefCell::new(None) };
}

/// Arms the current thread with a call's control while it lives; dropping it restores the call armed before.
/// It is not `Send`: it must be dropped on the thread it armed.
pub struct CallScope {
    previous: Option<Armed>,
    _not_send: PhantomData<*const ()>,
}
