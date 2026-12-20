use super::RunFolder;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;
use std::io::ErrorKind;

impl<'a, F: GitFiles> RunFolder<'a, F> {
    pub(crate) fn make(files: &'a F) -> Result<Self, VcsError> {
        loop {
            let path = files.fresh_name(&files.temp_dir(), "ccvcslib-run");
            match files.create_dir(&path) {
                Ok(()) => return Ok(Self { files, path }),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(VcsError::Failed(format!("cannot make a temporary folder: {error}").into())),
            }
        }
    }
}
