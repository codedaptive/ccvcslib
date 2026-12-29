// codechi:test zut
use crate::CallControl;
use std::time::Duration;

#[test]
fn unit_total_limit_sets_only_the_total_limit() {
    let short = Duration::from_millis(7);
    let long = Duration::from_secs(90);
    let rows = [
        ("set", CallControl::default().total_limit(long), long),
        ("later replaces", CallControl::default().total_limit(long).total_limit(short), short),
        ("zero", CallControl::default().total_limit(Duration::ZERO), Duration::ZERO),
        ("max", CallControl::default().total_limit(Duration::MAX), Duration::MAX),
    ];
    for (name, control, total) in rows {
        assert_eq!(control.git_limits(), (None, Some(total)), "{name}");
    }
}
