// codechi:test zut
use crate::call_scope::CallScope;
use ccvcslib_data::{CallControl, CancelHandle, Stop};
use std::path::PathBuf;
use std::time::Duration;

const FAR: Duration = Duration::from_secs(3600);

#[test]
fn unit_call_scope_check_answers_each_control() {
    assert_eq!(CallScope::check(), None, "nothing armed: check");
    assert!(!CallScope::armed(), "nothing armed: armed");

    let cancelled = CancelHandle::new();
    cancelled.cancel();
    let rows: [(&str, CallControl, bool, Option<Stop>); 5] = [
        ("default control", CallControl::default(), false, None),
        ("zero deadline", CallControl::default().deadline(Duration::ZERO), true, Some(Stop::DeadlinePassed)),
        ("far deadline", CallControl::default().deadline(FAR), true, None),
        ("cancelled handle", CallControl::default().cancel(&cancelled), true, Some(Stop::Cancelled)),
        (
            "cancelled handle and zero deadline",
            CallControl::default().deadline(Duration::ZERO).cancel(&cancelled),
            true,
            Some(Stop::Cancelled),
        ),
    ];
    for (name, control, armed, stop) in rows {
        let _scope = CallScope::enter(&control);
        assert_eq!(CallScope::armed(), armed, "{name}: armed");
        assert_eq!(CallScope::check(), stop, "{name}: check");
        assert_eq!(CallScope::stopped(), stop, "{name}: stopped");
    }
    assert_eq!(CallScope::check(), None, "after every scope dropped: check");
}

#[test]
fn unit_call_scope_first_stop_sticks() {
    let handle = CancelHandle::new();
    let _scope = CallScope::enter(&CallControl::default().deadline(Duration::ZERO).cancel(&handle));
    assert_eq!(CallScope::check(), Some(Stop::DeadlinePassed));
    handle.cancel();
    assert_eq!(CallScope::check(), Some(Stop::DeadlinePassed), "a later cancel does not replace the recorded stop");
    assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
}

#[test]
fn unit_call_scope_drop_restores_the_outer_call() {
    let outer = CallScope::enter(&CallControl::default().deadline(Duration::ZERO));
    {
        let _inner = CallScope::enter(&CallControl::default().deadline(FAR));
        assert_eq!(CallScope::check(), None, "inner far deadline");
        assert_eq!(CallScope::stopped(), None, "inner armed: its stop");
    }
    assert!(CallScope::armed(), "outer armed again");
    assert_eq!(CallScope::check(), Some(Stop::DeadlinePassed), "outer zero deadline answers again");
    assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed), "outer armed again: its stop");
    drop(outer);
    assert!(!CallScope::armed(), "nothing armed after the outer drops");
    assert_eq!(CallScope::check(), None, "nothing armed after the outer drops");
}

#[test]
fn unit_call_scope_note_locks_left_keeps_each_call_its_own_list() {
    let (a, b, c) = (PathBuf::from("/r/.git/index.lock"), PathBuf::from("/r/.git/HEAD.lock"), PathBuf::from("/s/x.lock"));
    CallScope::note_locks_left([a.clone()]);
    CallScope::note_failed_wait();
    assert!(!CallScope::failed_wait(), "unarmed failed-wait note is dropped");
    let outer = CallScope::enter(&CallControl::default().deadline(FAR));
    assert_eq!(outer.locks_left(), Vec::<PathBuf>::new(), "unarmed note is dropped; enter starts empty");
    assert!(!CallScope::failed_wait(), "enter starts unmarked");
    CallScope::note_locks_left([a.clone(), b.clone()]);
    CallScope::note_locks_left([b.clone(), a.clone()]);
    CallScope::note_failed_wait();
    assert!(CallScope::failed_wait(), "the armed call is marked");
    {
        let inner = CallScope::enter(&CallControl::default().deadline(FAR));
        assert!(!CallScope::failed_wait(), "a nested scope starts unmarked");
        CallScope::note_locks_left([c.clone()]);
        assert_eq!(inner.locks_left(), vec![c.clone()], "inner keeps its own list");
    }
    assert!(CallScope::failed_wait(), "outer mark after the inner drops");
    assert_eq!(outer.locks_left(), vec![a, b], "outer list after the inner drops, each path once");
}
