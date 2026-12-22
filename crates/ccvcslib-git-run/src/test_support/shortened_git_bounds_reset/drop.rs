use super::ShortenedGitBoundsReset;
use crate::SHORTENED_GIT_BOUNDS;

impl Drop for ShortenedGitBoundsReset {
    fn drop(&mut self) {
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(None));
    }
}
