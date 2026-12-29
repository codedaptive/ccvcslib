use crate::CallScope;
use ccvcslib_run_api::GitLimit;
use std::time::Duration;

const GIT_STALL: Duration = Duration::from_secs(10);
const GIT_CAP: Duration = Duration::from_secs(60);

pub(crate) fn git_limit_bounds(limit: GitLimit) -> Option<(Duration, Duration)> {
    let (stall, cap) = (GIT_STALL, GIT_CAP);
    #[cfg(any(test, feature = "test-support"))]
    let (stall, cap) = crate::SHORTENED_GIT_BOUNDS.get().unwrap_or((stall, cap));
    let (stuck, total) = CallScope::git_limits();
    let cap = total.unwrap_or(cap);
    match limit {
        GitLimit::Bounded => Some((stuck.unwrap_or(stall), cap)),
        GitLimit::BoundedWrite => Some((Duration::MAX, cap)),
        GitLimit::Unlimited => None,
    }
}
