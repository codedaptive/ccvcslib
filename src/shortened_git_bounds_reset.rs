use crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS;

pub(crate) struct ShortenedGitBoundsReset;

impl Drop for ShortenedGitBoundsReset {
    fn drop(&mut self) {
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(None));
    }
}
