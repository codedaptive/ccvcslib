// codechi:test zut
use crate::call_scope::CallScope;
use crate::join_unless_stopped::join_unless_stopped;
use ccvcslib_data::CallControl;
use std::sync::mpsc;
use std::time::Duration;

/// With nothing armed the thread is joined and its value answered; under a call already past its deadline a thread
/// that has not finished answers None, left running.
#[test]
fn a_finished_thread_joins_and_a_stopped_call_leaves_a_blocked_one() {
    assert_eq!(join_unless_stopped(std::thread::spawn(|| 7)), Some(7));

    let (sender, receiver) = mpsc::channel::<()>();
    let blocked = std::thread::spawn(move || receiver.recv().is_ok());
    let control = CallControl::default().deadline(Duration::ZERO);
    let scope = CallScope::enter(&control);
    assert_eq!(join_unless_stopped(blocked), None);
    drop(scope);
    drop(sender);
}
