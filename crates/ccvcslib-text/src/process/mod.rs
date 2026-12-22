mod child_is_working;
mod fork_path_order;
mod git_slot_count;
mod git_slot_folder;
#[cfg(unix)]
mod is_private_slot_file;
mod git_slot_order;
mod git_slot_in_process;
mod git_slot_var;
mod read_git_slot_token;
mod try_take_place;
mod not_a_folder;
mod is_option_like;
#[cfg(any(test, target_os = "linux"))]
mod activity_from_proc_stats;
mod masked_args;
mod bounded_stop_notice;
mod exit_signal;
mod run_failure;
mod read_system_version;
mod cannot_read;
#[cfg(test)]
mod cannot_read_tests;
#[cfg(test)]
mod child_is_working_tests;
#[cfg(test)]
mod activity_from_proc_stats_tests;
#[cfg(test)]
mod git_slot_count_tests;
#[cfg(test)]
mod git_slot_folder_tests;
#[cfg(test)]
mod git_slot_order_tests;
#[cfg(test)]
mod read_git_slot_token_tests;
#[cfg(test)]
mod try_take_place_tests;
#[cfg(all(test, unix))]
mod is_private_slot_file_tests;
#[cfg(test)]
mod not_a_folder_tests;
#[cfg(test)]
mod bounded_stop_notice_tests;
#[cfg(test)]
mod masked_args_tests;
#[cfg(all(test, unix))]
mod exit_signal_tests;
#[cfg(all(test, unix))]
mod run_failure_tests;
#[cfg(test)]
mod is_option_like_tests;
#[cfg(test)]
mod read_system_version_tests;
#[cfg(test)]
mod fork_path_order_tests;

#[cfg(any(test, target_os = "linux"))]
pub use activity_from_proc_stats::activity_from_proc_stats;
pub use bounded_stop_notice::bounded_stop_notice;
pub use cannot_read::cannot_read;
pub use child_is_working::child_is_working;
pub use exit_signal::exit_signal;
pub use fork_path_order::fork_path_order;
pub use git_slot_count::git_slot_count;
pub use git_slot_folder::git_slot_folder;
pub use git_slot_in_process::GIT_SLOT_IN_PROCESS;
pub use git_slot_order::git_slot_order;
pub use git_slot_var::GIT_SLOT_VAR;
pub use is_option_like::is_option_like;
#[cfg(unix)]
pub use is_private_slot_file::is_private_slot_file;
pub use masked_args::masked_args;
pub use not_a_folder::not_a_folder;
pub use read_git_slot_token::read_git_slot_token;
pub use read_system_version::read_system_version;
pub use run_failure::run_failure;
pub use try_take_place::try_take_place;
