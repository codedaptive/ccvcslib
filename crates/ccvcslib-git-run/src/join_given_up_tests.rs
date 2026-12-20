// codechi:test zut
//! `join_given_up`'s unit tests: with nothing armed on the test thread, and under a stopped call.

use crate::call_scope::CallScope;
use crate::join_given_up::join_given_up;
use ccvcslib_data::CallControl;
use std::time::{Duration, Instant};

/// No `until` is not given up; an `until` in the past is; one an hour ahead is not.
#[test]
fn given_up_only_once_until_has_come() {
    let now = Instant::now();
    let rows = [
        ("no until", None, false),
        ("until in the past", now.checked_sub(Duration::from_secs(1)), true),
        ("until an hour ahead", Some(now + Duration::from_secs(3600)), false),
    ];
    for (name, until, expected) in rows {
        assert_eq!(join_given_up(until), expected, "{name}");
    }
}

/// Under a call already past its deadline a join is given up, with no `until` too.
#[test]
fn given_up_once_the_armed_call_is_stopped() {
    let control = CallControl::default().deadline(Duration::ZERO);
    let _scope = CallScope::enter(&control);
    assert!(join_given_up(None));
}
