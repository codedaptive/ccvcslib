mod bounded_wait;
mod git_abandon;
mod git_wait;
mod read_child_activity;
mod call_scope;
mod locks_noted_after;
mod wait_bounded;
mod wait_until_stopped;
mod stop_failed_wait;
mod stop_git;
mod join_unless_stopped;
mod join_before;
mod join_given_up;
mod git_group;
mod git_stop;
#[cfg(windows)]
mod windows_job;
#[cfg(windows)]
mod windows_process_cpu;
#[cfg(test)]
mod call_scope_tests;
#[cfg(test)]
mod locks_noted_after_tests;
#[cfg(all(test, unix))]
#[path = "git_wait_tests.rs"]
mod git_wait_integration;
#[cfg(test)]
#[path = "join_unless_stopped_tests.rs"]
mod join_unless_stopped_integration;
#[cfg(test)]
#[path = "join_before_tests.rs"]
mod join_before_integration;
#[cfg(test)]
mod join_given_up_tests;
#[cfg(test)]
#[path = "read_child_activity_tests.rs"]
mod read_child_activity_integration;
#[cfg(test)]
#[path = "git_stop_tests.rs"]
mod git_stop_integration;
#[cfg(test)]
#[path = "git_stop_windows_tests.rs"]
mod git_stop_windows_integration;
#[cfg(test)]
#[path = "stop_failed_wait_tests.rs"]
mod stop_failed_wait_integration;
#[cfg(test)]
#[path = "wait_until_stopped_tests.rs"]
mod wait_until_stopped_integration;

pub use bounded_wait::BoundedWait;
pub use call_scope::CallScope;
pub use git_group::GitGroup;
pub use locks_noted_after::locks_noted_after;
pub use wait_bounded::wait_bounded;
pub(crate) use git_abandon::git_abandon;
pub(crate) use git_stop::git_stop;
pub(crate) use git_wait::git_wait;
pub(crate) use join_before::join_before;
pub(crate) use join_given_up::join_given_up;
pub(crate) use join_unless_stopped::join_unless_stopped;
pub(crate) use read_child_activity::read_child_activity;
pub(crate) use stop_failed_wait::stop_failed_wait;
pub(crate) use stop_git::stop_git;
pub(crate) use wait_until_stopped::wait_until_stopped;
#[cfg(windows)]
pub(crate) use windows_job::WindowsJob;
#[cfg(windows)]
pub(crate) use windows_process_cpu::windows_process_cpu;
