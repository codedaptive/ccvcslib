// codechi:test zut
//! `join_before`'s ZIT: a finished thread joins with or without `until`, and a thread that outlasts `until` is left
//! running (section 27, step 6). It lives in src to reach the crate-private `join_before`.

use crate::join_before::join_before;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// A finished thread's value comes back, with `until` None or Some; a thread blocked on a channel nobody sends on
/// answers None once `until` has come, left running, with nothing armed on this thread.
#[test]
fn a_finished_thread_joins_and_a_blocked_one_is_left_at_until() {
    assert_eq!(join_before(std::thread::spawn(|| 7), None), Some(7));
    let far = Instant::now() + Duration::from_secs(60);
    assert_eq!(join_before(std::thread::spawn(|| 7), Some(far)), Some(7));

    let (sender, receiver) = mpsc::channel::<()>();
    let blocked = std::thread::spawn(move || receiver.recv().is_ok());
    let start = Instant::now();
    let until = start + Duration::from_millis(50);
    assert_eq!(join_before(blocked, Some(until)), None);
    assert!(Instant::now() >= until, "answered before until");
    drop(sender);
}
