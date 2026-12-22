use super::RunFolder;
use crate::GitFiles;

impl<F: GitFiles> Drop for RunFolder<'_, F> {
    fn drop(&mut self) {
        let _ = self.files.remove_dir_all(&self.path);
    }
}
