mod counted_read;
mod git_reply_from;
mod git_run;
mod git_run_output;
mod git_run_child;
mod git_run_counted;
mod git_run_joined;
mod git_abandon;
mod git_read_failure;
mod git_joined_read;
mod git_command;
mod git_wait;
mod git_slot;
mod git_slot_folder_usable;
#[cfg(unix)]
mod is_private_slot_folder;
mod git_slot_held;
mod git_slot_wait;
mod in_process_place;
mod in_process_place_drop;
mod open_slot_file;
mod take_git_slot;
mod take_in_process_place;
mod try_slot_file;
mod git_spawn;
mod git_spawn_sets;
mod start_retry;
mod git_run_unlimited;
mod git_run_with_input;
mod git_run_signing;
mod git_limit_bounds;
#[cfg(any(test, feature = "test-support"))]
mod shortened_git_bounds;
#[cfg(any(test, feature = "test-support"))]
mod shortened_git_bounds_reset;
#[cfg(test)]
mod shortened_git_bounds_reset_tests;
mod git_program;
mod git_hook_run;
mod commit_with_hooks_run;
mod read_child_activity;
mod read_dot_git_entry;
mod unhashed_content;
mod call_scope;
mod locks_left_after;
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
mod git_run_fixed_diff;
mod git_run_no_config;
mod run_folder;
mod temp_index;
mod temp_index_seeded;
mod mark_outside_cone;
mod is_partial_copy;
mod own_git_dir;
mod read_ignore_level;
mod folder_entries;
mod holds_git;
mod walk_ignored_root;
mod reply_tree_id;
mod git_set_index_file;
mod git_check_tree;
mod git_fill_through_own_index;
mod private_index;
mod private_index_beside;
mod private_index_drop;
mod git_run_lock_paths;
mod git_run_lock_paths_full;
#[cfg(any(test, feature = "test-support"))]
mod test_temp_dir;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
mod stop_test_repo;
#[cfg(test)]
mod git_program_tests;
#[cfg(test)]
#[path = "unhashed_content_tests.rs"]
mod unhashed_content_integration;
#[cfg(test)]
mod counted_read_tests;
#[cfg(test)]
#[path = "read_dot_git_entry_tests.rs"]
mod read_dot_git_entry_integration;
#[cfg(test)]
mod git_limit_bounds_tests;
#[cfg(test)]
mod in_process_place_drop_tests;
#[cfg(all(test, unix))]
mod is_private_slot_folder_tests;
#[cfg(all(test, unix))]
mod git_reply_from_tests;
#[cfg(all(test, unix))]
mod git_read_failure_tests;
#[cfg(test)]
mod call_scope_tests;
#[cfg(test)]
mod locks_left_after_tests;
#[cfg(test)]
mod reply_tree_id_tests;
#[cfg(test)]
mod git_check_tree_tests;
#[cfg(test)]
#[path = "git_run_tests.rs"]
mod git_run_integration;
#[cfg(test)]
mod git_slot_wait_tests;
#[cfg(test)]
mod start_retry_tests;
#[cfg(test)]
#[path = "join_unless_stopped_tests.rs"]
mod join_unless_stopped_integration;
#[cfg(test)]
#[path = "join_before_tests.rs"]
mod join_before_integration;
#[cfg(test)]
mod join_given_up_tests;
#[cfg(all(test, unix))]
#[path = "git_run_signing_tests.rs"]
mod git_run_signing_integration;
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
#[path = "take_git_slot_tests.rs"]
mod take_git_slot_integration;
#[cfg(test)]
#[path = "wait_until_stopped_tests.rs"]
mod wait_until_stopped_integration;
use read_child_activity::read_child_activity;
pub use call_scope::CallScope;
pub use commit_with_hooks_run::commit_with_hooks_run;
pub use folder_entries::folder_entries;
pub use git_check_tree::git_check_tree;
pub use git_fill_through_own_index::git_fill_through_own_index;
pub use git_group::GitGroup;
pub use git_program::git_program;
pub use git_run::git_run;
pub use git_run_counted::git_run_counted;
pub use git_run_fixed_diff::git_run_fixed_diff;
pub use git_run_lock_paths::git_run_lock_paths;
pub use git_run_lock_paths_full::git_run_lock_paths_full;
pub use git_run_no_config::git_run_no_config;
pub use git_run_output::git_run_output;
pub use git_run_signing::git_run_signing;
pub use git_run_unlimited::git_run_unlimited;
pub use git_run_with_input::git_run_with_input;
pub use git_set_index_file::git_set_index_file;
pub use holds_git::holds_git;
pub use is_partial_copy::is_partial_copy;
pub use locks_left_after::locks_left_after;
pub use mark_outside_cone::mark_outside_cone;
pub use own_git_dir::own_git_dir;
pub use read_dot_git_entry::read_dot_git_entry;
pub use read_ignore_level::read_ignore_level;
pub use reply_tree_id::reply_tree_id;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use shortened_git_bounds::SHORTENED_GIT_BOUNDS;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use shortened_git_bounds_reset::ShortenedGitBoundsReset;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
#[doc(hidden)]
pub use stop_test_repo::stop_test_repo;
pub use temp_index::TempIndex;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use test_temp_dir::TempDir;
pub use unhashed_content::unhashed_content;
pub use wait_bounded::wait_bounded;
pub use walk_ignored_root::walk_ignored_root;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
mod stop_test_deadlines;
#[cfg(all(any(test, feature = "test-support"), any(unix, windows)))]
#[doc(hidden)]
pub use stop_test_deadlines::STOP_DEADLINES;
