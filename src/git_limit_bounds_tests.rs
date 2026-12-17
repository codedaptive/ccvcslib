// codechi:test zut
use super::git_limit::GitLimit;
use super::git_limit_bounds::git_limit_bounds;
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
