mod git_reply;
mod git_limit;
mod reply_bytes;
mod reply_error;
mod reply_line;
mod reply_text;
mod reply_utf8_line;
mod stderr_means_no_working_copy;
#[cfg(test)]
mod reply_error_tests;
#[cfg(test)]
mod reply_line_tests;
#[cfg(test)]
mod reply_text_tests;
#[cfg(test)]
mod reply_utf8_line_tests;
#[cfg(test)]
mod reply_bytes_tests;
#[cfg(test)]
mod stderr_means_no_working_copy_tests;
pub use git_limit::GitLimit;
pub use git_reply::GitReply;
pub use reply_bytes::reply_bytes;
pub use reply_error::reply_error;
pub use reply_line::reply_line;
pub use reply_text::reply_text;
pub use reply_utf8_line::reply_utf8_line;
pub use stderr_means_no_working_copy::stderr_means_no_working_copy;
#[cfg(any(test, feature = "test-support"))]
mod git_run_fixture;
#[cfg(any(test, feature = "test-support"))]
mod git_run_contract;
#[cfg(any(test, feature = "test-support"))]
mod git_run_scope_rows;
#[cfg(any(test, feature = "test-support"))]
mod git_run_object_heads_rows;
mod object_heads_cut;
pub use object_heads_cut::ObjectHeadsCut;
#[cfg(any(test, feature = "test-support"))]
mod git_files_fixture;
#[cfg(any(test, feature = "test-support"))]
mod git_files_contract;
#[cfg(any(test, feature = "test-support"))]
mod git_files_write_rows;
#[cfg(test)]
mod git_run_contract_tests;
#[cfg(test)]
mod git_files_contract_tests;
#[cfg(any(test, feature = "test-support"))]
pub use git_run_fixture::GitRunFixture;
#[cfg(any(test, feature = "test-support"))]
pub use git_run_contract::git_run_contract;
#[cfg(any(test, feature = "test-support"))]
pub use git_files_fixture::GitFilesFixture;
#[cfg(any(test, feature = "test-support"))]
pub use git_files_contract::git_files_contract;
mod git_files;
mod git_lock_paths_request;
mod git_request;
mod git_run;
mod path_kind;
mod run_folder;
#[cfg(test)]
mod run_folder_tests;
pub use git_files::GitFiles;
pub use git_lock_paths_request::GitLockPathsRequest;
pub use git_request::GitRequest;
pub use git_run::GitRun;
pub use path_kind::PathKind;
pub use run_folder::RunFolder;
#[cfg(any(test, feature = "test-support"))]
mod git_asked;
#[cfg(any(test, feature = "test-support"))]
mod git_files_asked;
#[cfg(any(test, feature = "test-support"))]
mod git_scripted;
#[cfg(any(test, feature = "test-support"))]
mod scripted_git_files;
#[cfg(any(test, feature = "test-support"))]
mod scripted_git_run;
#[cfg(any(test, feature = "test-support"))]
mod scripted_output;
#[cfg(any(test, feature = "test-support"))]
mod scripted_path;
#[cfg(any(test, feature = "test-support"))]
pub use git_asked::GitAsked;
#[cfg(any(test, feature = "test-support"))]
pub use git_files_asked::GitFilesAsked;
#[cfg(any(test, feature = "test-support"))]
pub use git_scripted::GitScripted;
#[cfg(any(test, feature = "test-support"))]
pub use scripted_git_files::ScriptedGitFiles;
#[cfg(any(test, feature = "test-support"))]
pub use scripted_git_run::ScriptedGitRun;
#[cfg(any(test, feature = "test-support"))]
pub use scripted_output::scripted_output;
#[cfg(any(test, feature = "test-support"))]
pub use scripted_path::ScriptedPath;
#[cfg(test)]
mod scripted_output_tests;
#[cfg(test)]
mod scripted_git_files_tests;
#[cfg(test)]
mod scripted_git_files_copy_tests;
#[cfg(test)]
mod scripted_git_run_tests;
