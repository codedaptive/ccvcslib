use super::RunFolder;
use std::path::Path;

impl RunFolder {
    pub fn path(&self) -> &Path {
        &self.0
    }
}
