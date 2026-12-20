use super::RunFolder;
use std::path::Path;

impl RunFolder {
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}
