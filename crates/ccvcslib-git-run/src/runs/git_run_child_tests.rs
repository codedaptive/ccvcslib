// codechi:test zut
use super::join_deadline;
use std::time::{Duration, Instant};

#[test]
fn signing_joins_share_the_total_from_the_start_of_the_wait() {
    let start = Instant::now();
    for (bounds, expected) in [
        (Some((Duration::MAX, Duration::from_millis(125))), Some(start + Duration::from_millis(125))),
        (Some((Duration::MAX, Duration::ZERO)), Some(start)),
        (Some((Duration::MAX, Duration::MAX)), None),
        (None, None),
    ] {
        assert_eq!(join_deadline(start, bounds), expected, "{bounds:?}");
    }
}
