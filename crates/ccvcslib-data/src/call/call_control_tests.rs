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
