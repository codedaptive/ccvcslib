mod folder_entries;
use folder_entries::folder_entries;
mod holds_git;
use holds_git::holds_git;
mod read_ignore_level;
use read_ignore_level::read_ignore_level;
mod walk_ignored_root;
use walk_ignored_root::walk_ignored_root;
mod git_ignore_rule_files;
mod git_ignored_folders;
mod git_is_ignored;
mod git_untracked_folders;
mod rule_files_reply;
mod git_ignore_rule_files_by_role;
mod git_folder_ignored_files;
mod git_folder_ignored_folders;
#[cfg(test)]
mod rule_files_reply_tests;
pub use git_folder_ignored_files::git_folder_ignored_files;
pub use git_folder_ignored_folders::git_folder_ignored_folders;
pub use git_ignore_rule_files::git_ignore_rule_files;
pub use git_ignore_rule_files_by_role::git_ignore_rule_files_by_role;
pub use git_ignored_folders::git_ignored_folders;
pub use git_is_ignored::git_is_ignored;
pub use git_untracked_folders::git_untracked_folders;
pub(crate) use rule_files_reply::rule_files_reply;

#[cfg(test)]
mod assert_read;
#[cfg(test)]
mod folder_entries_tests;
#[cfg(test)]
mod git_folder_ignored_files_tests;
#[cfg(test)]
mod git_folder_ignored_folders_tests;
#[cfg(test)]
mod git_ignore_rule_files_tests;
#[cfg(test)]
mod git_ignore_rule_files_by_role_tests;
#[cfg(test)]
mod git_ignored_folders_tests;
#[cfg(test)]
mod git_is_ignored_tests;
#[cfg(test)]
mod git_untracked_folders_tests;
#[cfg(test)]
mod holds_git_tests;
#[cfg(test)]
mod read_ignore_level_tests;
#[cfg(test)]
mod walk_ignored_root_tests;
