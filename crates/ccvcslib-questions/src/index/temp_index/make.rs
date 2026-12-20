use super::TempIndex;
use crate::RunFolder;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;

impl<'a, F: GitFiles> TempIndex<'a, F> {
    pub(crate) fn make(files: &'a F) -> Result<Self, VcsError> {
        let folder = RunFolder::make(files)?;
        let path = folder.path().join("index");
        let Some(index) = path.to_str().map(str::to_owned) else {
            return Err(VcsError::Failed(format!("temporary index path is not UTF-8: {}", path.display()).into()));
        };
        Ok(Self { _folder: folder, index })
    }
}
