use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;
use std::path::Path;

pub(crate) fn read_hooked_message(files: &impl GitFiles, path: &Path) -> Result<String, VcsError> {
    let bytes = files.read_bytes(path)
        .map_err(|error| VcsError::Failed(format!("cannot read the message back: {error}").into()))?;
    let hooked = String::from_utf8(bytes).map_err(|_| VcsError::Failed("hooked message is not UTF-8".into()))?;
    if hooked.contains('\0') {
        return Err(VcsError::Failed("message contains NUL".into()));
    }
    Ok(hooked)
}
