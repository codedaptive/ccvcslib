// codechi:test zut
use crate::{CallControl, CancelHandle};
use std::time::Duration;

#[test]
fn unit_call_control_builders_set_what_they_say() {
    let first = CancelHandle::new();
    let second = CancelHandle::new();
    let rows: [(&str, CallControl, Option<Duration>, Option<&CancelHandle>); 5] = [
        ("default", CallControl::default(), None, None),
        ("deadline", CallControl::default().deadline(Duration::from_secs(2)), Some(Duration::from_secs(2)), None),
        (
            "later deadline replaces",
            CallControl::default().deadline(Duration::from_secs(2)).deadline(Duration::from_millis(7)),
            Some(Duration::from_millis(7)),
            None,
        ),
        ("cancel", CallControl::default().cancel(&first), None, Some(&first)),
        ("later cancel replaces", CallControl::default().cancel(&first).cancel(&second), None, Some(&second)),
    ];
    for (name, control, deadline, handle) in rows {
        assert_eq!(control.deadline_after(), deadline, "{name}: deadline");
        assert_eq!(control.cancel_handle().is_some(), handle.is_some(), "{name}: handle present");
        if let (Some(kept), Some(handle)) = (control.cancel_handle(), handle) {
            assert!(!kept.is_cancelled(), "{name}: the handle kept is not one cancelled before");
            handle.cancel();
            assert!(kept.is_cancelled(), "{name}: the control keeps a clone of the handle given");
        }
    }
}

#[test]
fn unit_call_control_settings_keep_each_other() {
    let handle = CancelHandle::new();
    let after = Duration::from_secs(2);
    let stuck = Duration::from_secs(3);
    let total = Duration::from_secs(5);
    let rows = [
        ("limits last", CallControl::default().deadline(after).cancel(&handle).stuck_limit(stuck).total_limit(total)),
        ("limits first", CallControl::default().stuck_limit(stuck).total_limit(total).deadline(after).cancel(&handle)),
    ];
    handle.cancel();
    for (name, control) in rows {
        assert_eq!(control.deadline_after(), Some(after), "{name}: deadline");
        assert!(control.cancel_handle().is_some_and(CancelHandle::is_cancelled), "{name}: handle");
        assert_eq!(control.git_limits(), (Some(stuck), Some(total)), "{name}: limits");
    }
}
