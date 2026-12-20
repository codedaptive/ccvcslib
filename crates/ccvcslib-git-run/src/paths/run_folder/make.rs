use super::RunFolder;
use crate::RealGitFiles;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;

impl RunFolder {
    pub(crate) fn make() -> Result<RunFolder, VcsError> {
        loop {
            let path = RealGitFiles.fresh_name(&std::env::temp_dir(), "ccvcslib-run");
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(RunFolder(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(VcsError::Failed(format!("cannot make a temporary folder: {error}").into())),
            }
        }
    }
}
