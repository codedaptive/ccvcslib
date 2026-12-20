mod read_dot_git_entry;
mod unhashed_content;
mod run_folder;
mod is_partial_copy;
mod own_git_dir;
mod read_ignore_level;
mod folder_entries;
mod holds_git;
mod walk_ignored_root;
#[cfg(test)]
#[path = "unhashed_content_tests.rs"]
mod unhashed_content_integration;
#[cfg(test)]
#[path = "read_dot_git_entry_tests.rs"]
mod read_dot_git_entry_integration;

pub use folder_entries::folder_entries;
pub use holds_git::holds_git;
pub use is_partial_copy::is_partial_copy;
pub use own_git_dir::own_git_dir;
pub use read_dot_git_entry::read_dot_git_entry;
pub use read_ignore_level::read_ignore_level;
pub use unhashed_content::unhashed_content;
pub use walk_ignored_root::walk_ignored_root;
pub(crate) use run_folder::RunFolder;
