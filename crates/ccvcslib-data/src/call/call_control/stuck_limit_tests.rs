// codechi:test zut
use crate::CallControl;
use std::time::Duration;

#[test]
fn unit_stuck_limit_sets_only_the_stuck_limit() {
    let short = Duration::from_millis(7);
    let long = Duration::from_secs(90);
    let rows = [
        ("set", CallControl::default().stuck_limit(long), long),
        ("later replaces", CallControl::default().stuck_limit(long).stuck_limit(short), short),
        ("zero", CallControl::default().stuck_limit(Duration::ZERO), Duration::ZERO),
        ("max", CallControl::default().stuck_limit(Duration::MAX), Duration::MAX),
    ];
    for (name, control, stuck) in rows {
        assert_eq!(control.git_limits(), (Some(stuck), None), "{name}");
    }
}
