// codechi:test zut
use crate::{git_limit_bounds, CallScope, ShortenedGitBoundsReset, SHORTENED_GIT_BOUNDS};
use ccvcslib_data::CallControl;
use ccvcslib_run_api::GitLimit;
use std::time::Duration;

#[test]
fn each_git_limit_has_its_specified_bounds() {
    let rows = [
        (GitLimit::Bounded, Some((Duration::from_secs(10), Duration::from_secs(60)))),
        (GitLimit::BoundedWrite, Some((Duration::MAX, Duration::from_secs(60)))),
        (GitLimit::Unlimited, None),
    ];
    for (limit, expected) in rows {
        assert_eq!(git_limit_bounds(limit), expected, "{limit:?}");
    }
}

#[test]
fn each_git_limit_respects_its_applicable_settings() {
    let stuck = Duration::from_millis(250);
    let total = Duration::from_secs(120);
    let _scope = CallScope::enter(&CallControl::default().stuck_limit(stuck).total_limit(total));
    for (limit, expected) in [
        (GitLimit::Bounded, Some((stuck, total))),
        (GitLimit::BoundedWrite, Some((Duration::MAX, total))),
        (GitLimit::Unlimited, None),
    ] {
        assert_eq!(git_limit_bounds(limit), expected, "{limit:?}");
    }
}

#[test]
fn each_setting_overrides_only_its_own_shortened_bound() {
    let _reset = ShortenedGitBoundsReset;
    let stuck = Duration::from_secs(1);
    let total = Duration::from_secs(2);
    SHORTENED_GIT_BOUNDS.set(Some((stuck, total)));
    for (control, expected) in [
        (CallControl::default().stuck_limit(Duration::ZERO), (Duration::ZERO, total)),
        (CallControl::default().total_limit(Duration::ZERO), (stuck, Duration::ZERO)),
    ] {
        let _scope = CallScope::enter(&control);
        assert_eq!(git_limit_bounds(GitLimit::Bounded), Some(expected), "{control:?}");
    }
}
