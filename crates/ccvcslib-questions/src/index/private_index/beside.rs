use super::PrivateIndex;
use ccvcslib_run_api::GitFiles;
use std::path::Path;

impl<'a, F: GitFiles> PrivateIndex<'a, F> {
    pub(in crate::index) fn beside(files: &'a F, index: &Path) -> Self {
        let folder = index.parent().unwrap_or(Path::new("."));
        loop {
            let mut path = files.fresh_name(folder, "ccvcslib-fill");
            path.as_mut_os_string().push(".index");
            if files.kind(&path, false).is_err() {
                return Self { files, path };
            }
        }
    }
}
