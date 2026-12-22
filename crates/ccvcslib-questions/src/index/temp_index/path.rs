use super::TempIndex;
use ccvcslib_run_api::GitFiles;
use std::path::Path;

impl<F: GitFiles> TempIndex<'_, F> {
    pub(crate) fn path(&self) -> &Path {
        Path::new(&self.index)
    }
}
