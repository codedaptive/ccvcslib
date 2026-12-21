use super::RunFolder;
use crate::GitFiles;
use std::path::Path;

impl<F: GitFiles> RunFolder<'_, F> {
    #[doc(hidden)]
    pub fn path(&self) -> &Path {
        &self.path
    }
}
