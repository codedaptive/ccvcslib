#[cfg(any(test, feature = "test-support"))]
mod test_support;
mod slots;
mod processes;
mod index;
mod paths;
mod commands;
mod runs;

#[cfg(any(test, feature = "test-support"))]
pub use test_support::*;
pub(crate) use slots::*;
pub use processes::*;
pub use index::*;
pub use paths::*;
pub use commands::*;
pub use runs::*;
pub(crate) use processes::read_child_activity;
mod real_git_files;
mod real_git_run;
mod run_under;
#[cfg(test)]
mod run_under_tests;
#[cfg(test)]
mod real_git_run_tests;
#[cfg(test)]
mod real_git_files_tests;
pub use real_git_files::RealGitFiles;
pub use real_git_run::RealGitRun;
pub use run_under::run_under;
