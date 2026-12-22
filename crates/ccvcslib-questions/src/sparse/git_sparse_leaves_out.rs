use ccvcslib_text::cannot_read;
use ccvcslib_text::ignore_verdict;
use crate::own_git_dir;
use ccvcslib_text::parse_ignore_file;
use ccvcslib_text::sparse_query_path;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;
use std::io::ErrorKind;
use std::path::Path;

pub fn git_sparse_leaves_out(files: &impl GitFiles, dir: &Path, path: &str) -> Result<bool, VcsError> {
    let (rest, is_folder) = sparse_query_path(path)?;
    let git_dir = own_git_dir(files, dir).ok_or_else(|| VcsError::Failed("no .git of its own".into()))?;
    let file = git_dir.join("info").join("sparse-checkout");
    let bytes = match files.read_bytes(&file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(cannot_read(&file, error)),
    };
    let patterns = parse_ignore_file(&bytes);
    let rest = rest.as_bytes();
    let folders_above = rest.iter().enumerate().rev().filter(|(_, &byte)| byte == b'/');
    let verdict = std::iter::once((rest, is_folder))
        .chain(folders_above.map(|(at, _)| (&rest[..at], true)))
        .find_map(|(candidate, as_folder)| ignore_verdict(&patterns, candidate, as_folder));
    Ok(verdict != Some(true))
}
