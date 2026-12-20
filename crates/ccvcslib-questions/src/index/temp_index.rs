use crate::RunFolder;
use ccvcslib_run_api::GitFiles;

mod env;
mod make;
mod path;

pub(crate) struct TempIndex<'a, F: GitFiles> {
    _folder: RunFolder<'a, F>,
    index: String,
}
