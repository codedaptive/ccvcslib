// codechi:test zut
use crate::CallControl;
use std::time::Duration;

#[test]
fn unit_git_limits_answers_stuck_then_total() {
    let stuck = Duration::from_secs(3);
    let total = Duration::from_secs(5);
    let rows = [
        ("default", CallControl::default(), (None, None)),
        ("stuck set first", CallControl::default().stuck_limit(stuck).total_limit(total), (Some(stuck), Some(total))),
        ("total set first", CallControl::default().total_limit(total).stuck_limit(stuck), (Some(stuck), Some(total))),
    ];
    for (name, control, limits) in rows {
        assert_eq!(control.git_limits(), limits, "{name}");
    }
}
