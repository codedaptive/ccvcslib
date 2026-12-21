use ccvcslib_text::cannot_read;
use ccvcslib_data::IgnoreLevel;
use ccvcslib_text::parse_ignore_file;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn read_ignore_level(files: &impl GitFiles, folder: &Path, rel: &[u8]) -> Result<IgnoreLevel, VcsError> {
    let rules = folder.join(".gitignore");
    let patterns = match files.read_bytes(&rules) {
        Ok(bytes) => parse_ignore_file(&bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(cannot_read(&rules, error)),
    };
    Ok((if rel.is_empty() { 0 } else { rel.len() + 1 }, patterns))
}
