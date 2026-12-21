use ccvcslib_run_api::GitFiles;
use std::path::PathBuf;

mod beside;
mod drop;

pub(super) struct PrivateIndex<'a, F: GitFiles> {
    files: &'a F,
    pub(super) path: PathBuf,
}
