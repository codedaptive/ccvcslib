// codechi:test zut
use super::CallScope;
use ccvcslib_data::CallControl;
use std::time::Duration;

#[test]
fn nested_calls_use_only_their_own_limits() {
    let stuck = Duration::from_secs(12);
    let total = Duration::from_secs(90);
    let outer = CallScope::enter(&CallControl::default().stuck_limit(stuck).total_limit(total));
    for (control, limits) in [
        (CallControl::default(), (None, None)),
        (CallControl::default().total_limit(Duration::ZERO), (None, Some(Duration::ZERO))),
    ] {
        let inner = CallScope::enter(&control);
        assert_eq!(CallScope::git_limits(), limits, "{control:?}");
        drop(inner);
        assert_eq!(CallScope::git_limits(), (Some(stuck), Some(total)));
    }
    drop(outer);
    assert_eq!(CallScope::git_limits(), (None, None));
}
