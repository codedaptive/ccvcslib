mod account_gitlinks;
#[cfg(test)]
mod account_gitlinks_tests;
pub(crate) use account_gitlinks::account_gitlinks;
mod exit_error_with_stdout;
mod git_added_lines;
mod git_changed_between;
mod git_changes;
mod git_dirty_paths;
mod git_files;
#[cfg(test)]
mod git_files_tests;
mod git_tracked_entries;
mod git_track_paths_with_kinds;
mod git_stage_all;
mod git_working_copy_changes;
mod git_tracked_diff;
mod git_uncommitted_diff;
mod git_uncommitted_diff_as_stored;
mod git_untracked_entries;
mod git_working_tree_diff;
mod git_tracked_changes;
mod git_uncommitted_paths;
mod staged_listing;
mod git_index_entries;
mod git_tracks_path;
mod git_check_tree;
#[cfg(test)]
pub(crate) mod git_check_tree_tests;
mod git_set_index_file;
#[cfg(test)]
mod git_set_index_file_tests;
mod git_set_index;
mod git_write_paths_from;
#[cfg(test)]
mod git_uncommitted_paths_tests;
#[cfg(test)]
mod git_stage_all_tests;
#[cfg(test)]
mod git_track_paths_with_kinds_tests;
#[cfg(test)]
mod exit_error_with_stdout_tests;
#[cfg(test)]
mod git_added_lines_tests;
#[cfg(test)]
mod git_changed_between_tests;
#[cfg(test)]
mod git_changes_tests;
#[cfg(test)]
mod git_dirty_paths_tests;
#[cfg(test)]
mod git_index_entries_tests;
#[cfg(test)]
mod git_tracked_changes_tests;
#[cfg(test)]
mod git_tracked_diff_tests;
#[cfg(test)]
mod git_tracked_entries_tests;
#[cfg(test)]
mod git_tracks_path_tests;
#[cfg(test)]
mod git_uncommitted_diff_tests;
#[cfg(test)]
mod git_uncommitted_diff_as_stored_tests;
#[cfg(test)]
mod git_untracked_entries_tests;
#[cfg(test)]
mod git_working_copy_changes_tests;
#[cfg(test)]
mod git_working_tree_diff_tests;
#[cfg(test)]
mod staged_listing_tests;
#[cfg(test)]
mod git_set_index_tests;
#[cfg(test)]
mod git_write_paths_from_tests;
pub use git_added_lines::git_added_lines;
pub use git_changed_between::git_changed_between;
pub use git_changes::git_changes;
pub use git_dirty_paths::git_dirty_paths;
pub use git_files::git_files;
pub use git_index_entries::git_index_entries;
pub use git_set_index::git_set_index;
pub use git_stage_all::git_stage_all;
pub use git_track_paths_with_kinds::git_track_paths_with_kinds;
pub use git_tracked_changes::git_tracked_changes;
pub use git_tracked_entries::git_tracked_entries;
pub use git_tracks_path::git_tracks_path;
pub use git_uncommitted_diff::git_uncommitted_diff;
pub use git_uncommitted_diff_as_stored::git_uncommitted_diff_as_stored;
pub use git_uncommitted_paths::git_uncommitted_paths;
pub use git_untracked_entries::git_untracked_entries;
pub use git_working_copy_changes::git_working_copy_changes;
pub use git_working_tree_diff::git_working_tree_diff;
pub use git_write_paths_from::git_write_paths_from;
pub(crate) use exit_error_with_stdout::exit_error_with_stdout;
pub(crate) use git_tracked_diff::git_tracked_diff;
pub(crate) use staged_listing::staged_listing;
pub(crate) use git_check_tree::git_check_tree;
pub(crate) use git_set_index_file::git_set_index_file;
