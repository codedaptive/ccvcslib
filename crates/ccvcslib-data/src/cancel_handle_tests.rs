// codechi:test zut
use crate::CancelHandle;
use std::thread;

#[test]
fn unit_cancel_handle_is_seen_by_every_clone_and_thread() {
    let fresh = CancelHandle::new();
    assert!(!fresh.is_cancelled(), "a new handle is not cancelled");

    let original = CancelHandle::new();
    original.clone().cancel();
    assert!(original.is_cancelled(), "cancel on a clone is seen by the original");

    let twice = CancelHandle::new();
    twice.cancel();
    twice.cancel();
    assert!(twice.is_cancelled(), "cancel twice stays cancelled");

    let shared = CancelHandle::new();
    let other = shared.clone();
    thread::spawn(move || other.cancel()).join().unwrap();
    assert!(shared.is_cancelled(), "cancel from another thread is seen");
}
