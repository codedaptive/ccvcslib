mod counted_read;
mod git_reply_from;
mod git_run;
mod git_run_object_heads;
mod chunk;
mod git_run_output;
mod git_run_child;
mod git_run_counted;
mod git_run_joined;
mod git_read_failure;
mod git_joined_read;
mod git_run_with_input;
mod git_run_signing;
mod git_run_no_config;
mod git_run_lock_paths_full;
mod read_all;
#[cfg(test)]
mod read_all_tests;
#[cfg(test)]
mod counted_read_tests;
#[cfg(all(test, unix))]
mod git_reply_from_tests;
#[cfg(all(test, unix))]
mod git_read_failure_tests;
#[cfg(test)]
#[path = "git_run_tests.rs"]
mod git_run_integration;
#[cfg(all(test, unix))]
#[path = "git_run_signing_tests.rs"]
mod git_run_signing_integration;

pub use git_run::git_run;
pub use git_run_counted::git_run_counted;
pub use git_run_lock_paths_full::git_run_lock_paths_full;
pub use git_run_no_config::git_run_no_config;
pub use git_run_output::git_run_output;
pub use git_run_signing::git_run_signing;
pub use git_run_with_input::git_run_with_input;
pub(crate) use counted_read::CountedRead;
pub(crate) use git_joined_read::git_joined_read;
pub(crate) use git_read_failure::git_read_failure;
pub(crate) use git_reply_from::git_reply_from;
pub(crate) use git_run_child::git_run_child;
pub(crate) use read_all::read_all;
pub(crate) use git_run_object_heads::git_run_object_heads;
pub(crate) use chunk::CHUNK;
pub(crate) use git_run_joined::git_run_joined;
