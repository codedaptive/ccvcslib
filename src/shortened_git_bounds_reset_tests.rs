// codechi:test zut
use crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS;
use crate::shortened_git_bounds_reset::ShortenedGitBoundsReset;
use std::time::Duration;

#[test]
fn unit_shortened_git_bounds_reset_clears_the_bounds_when_dropped() {
    SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(2)))));
    let reset = ShortenedGitBoundsReset;
    assert_eq!(
        SHORTENED_GIT_BOUNDS.with(std::cell::Cell::get),
        Some((Duration::from_secs(1), Duration::from_secs(2)))
    );
    drop(reset);
    assert_eq!(SHORTENED_GIT_BOUNDS.with(std::cell::Cell::get), None);
}
