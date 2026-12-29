// codechi:test zut
use super::CallScope;
use ccvcslib_data::{CallControl, CancelHandle, Stop};
use std::time::Duration;

#[test]
fn git_limits_do_not_arm_or_replace_call_stops() {
    let limits = CallControl::default().stuck_limit(Duration::ZERO).total_limit(Duration::ZERO);
    let handle = CancelHandle::new();
    handle.cancel();
    for (control, stop) in [
        (limits.clone(), None),
        (limits.clone().deadline(Duration::ZERO), Some(Stop::DeadlinePassed)),
        (limits.cancel(&handle), Some(Stop::Cancelled)),
    ] {
        let _scope = CallScope::enter(&control);
        assert_eq!(CallScope::armed(), stop.is_some(), "{control:?}");
        assert_eq!(CallScope::check(), stop, "{control:?}");
    }
}
