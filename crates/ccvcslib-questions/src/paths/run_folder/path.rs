use super::RunFolder;
use ccvcslib_run_api::GitFiles;
use std::path::Path;

impl<F: GitFiles> RunFolder<'_, F> {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}
