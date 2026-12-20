use ccvcslib_run_api::GitFiles;
use std::path::PathBuf;

mod drop;
mod make;
mod path;

pub(crate) struct RunFolder<'a, F: GitFiles> {
    files: &'a F,
    path: PathBuf,
}
