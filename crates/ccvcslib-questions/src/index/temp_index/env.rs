use super::TempIndex;
use ccvcslib_run_api::GitFiles;
use ccvcslib_text::index_env_pairs;

impl<F: GitFiles> TempIndex<'_, F> {
    pub(crate) fn env(&self) -> [(&'static str, Option<&str>); 4] {
        index_env_pairs(&self.index)
    }
}
