use ccvcslib_run_api::GitFiles;
use std::path::PathBuf;

mod beside;
#[cfg(test)]
mod beside_tests;
mod drop;
#[cfg(test)]
mod drop_tests;

pub(super) struct PrivateIndex<'a, F: GitFiles> {
    files: &'a F,
    pub(super) path: PathBuf,
}
