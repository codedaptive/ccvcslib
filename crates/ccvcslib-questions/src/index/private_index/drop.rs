use super::PrivateIndex;
use ccvcslib_run_api::GitFiles;
use ccvcslib_text::with_lock_suffix;

impl<F: GitFiles> Drop for PrivateIndex<'_, F> {
    fn drop(&mut self) {
        let _ = self.files.remove_file(&self.path);
        let _ = self.files.remove_file(&with_lock_suffix(&self.path));
    }
}
