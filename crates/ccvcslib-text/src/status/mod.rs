mod parse_added_lines;
mod parse_hunk_header;
mod parse_working_copy_changes;
mod parse_changes_status;
mod parse_name_status;
mod parse_porcelain_status;
mod status_paths;
mod parse_patch_id;
#[cfg(test)]
mod parse_patch_id_tests;
#[cfg(test)]
mod parse_working_copy_changes_tests;
#[cfg(test)]
mod parse_name_status_tests;
#[cfg(test)]
mod parse_porcelain_status_tests;
#[cfg(test)]
mod parse_changes_status_tests;
#[cfg(test)]
mod parse_added_lines_tests;
#[cfg(test)]
mod parse_hunk_header_tests;
#[cfg(test)]
mod status_paths_tests;

pub(crate) use parse_hunk_header::parse_hunk_header;

pub use parse_added_lines::parse_added_lines;
pub use parse_changes_status::parse_changes_status;
pub use parse_name_status::parse_name_status;
pub use parse_patch_id::parse_patch_id;
pub use parse_porcelain_status::parse_porcelain_status;
pub use parse_working_copy_changes::parse_working_copy_changes;
pub use status_paths::status_paths;
