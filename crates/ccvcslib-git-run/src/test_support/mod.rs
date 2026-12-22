#[cfg(any(test, feature = "test-support"))]
mod shortened_git_bounds;
#[cfg(any(test, feature = "test-support"))]
mod shortened_git_bounds_reset;
#[cfg(test)]
mod shortened_git_bounds_reset_tests;
#[cfg(any(test, feature = "test-support"))]
mod test_temp_dir;
#[cfg(test)]
mod test_temp_dir_tests;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
mod stop_test_repo;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
mod stop_test_deadlines;

#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use shortened_git_bounds::SHORTENED_GIT_BOUNDS;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use shortened_git_bounds_reset::ShortenedGitBoundsReset;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
#[doc(hidden)]
pub use stop_test_repo::stop_test_repo;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use test_temp_dir::TempDir;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
#[doc(hidden)]
pub use stop_test_deadlines::STOP_DEADLINES;
