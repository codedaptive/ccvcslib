use ccvcslib_run_api::{GitFiles, RunFolder};

mod env;
mod make;
mod path;

pub(crate) struct TempIndex<'a, F: GitFiles> {
    _folder: RunFolder<'a, F>,
    index: String,
}
