use ccvcslib_text::cannot_read;
use ccvcslib_data::VcsError;
use std::ffi::OsStr;
use ccvcslib_run_api::{GitFiles, PathKind};
use std::path::{Path, PathBuf};

pub(crate) fn folder_entries(files: &impl GitFiles, folder: &Path, rel: &[u8]) -> Result<Vec<(PathBuf, Vec<u8>, bool)>, VcsError> {
    let mut out = Vec::new();
    for path in files.read_dir(folder).map_err(|error| cannot_read(folder, error))? {
        let Some(name) = path.file_name() else { continue };
        if name == ".git" || name == ".jj" {
            continue;
        }
        let is_folder = files.kind(&path, false).map_err(|error| cannot_read(&path, error))? == PathKind::Folder;
        let mut child_rel = rel.to_vec();
        if !child_rel.is_empty() {
            child_rel.push(b'/');
        }
        child_rel.extend_from_slice(name_bytes(name));
        #[cfg(not(unix))]
        ccvcslib_text::path_from_bytes(&child_rel)?;
        out.push((path, child_rel, is_folder));
    }
    Ok(out)
}

#[cfg(unix)]
fn name_bytes(name: &OsStr) -> &[u8] {
    std::os::unix::ffi::OsStrExt::as_bytes(name)
}

#[cfg(not(unix))]
fn name_bytes(name: &OsStr) -> &[u8] {
    name.as_encoded_bytes()
}
