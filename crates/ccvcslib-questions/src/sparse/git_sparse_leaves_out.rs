use super::read_sparse_file::read_sparse_file;
use ccvcslib_text::ignore_verdict;
use ccvcslib_text::parse_ignore_file;
use ccvcslib_text::sparse_query_path;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;
use std::path::Path;

pub fn git_sparse_leaves_out(files: &impl GitFiles, dir: &Path, path: &str) -> Result<bool, VcsError> {
    let (rest, is_folder) = sparse_query_path(path)?;
    let Some((_, bytes)) = read_sparse_file(files, dir)? else { return Ok(false) };
    let patterns = parse_ignore_file(&bytes);
    let rest = rest.as_bytes();
    let folders_above = rest.iter().enumerate().rev().filter(|(_, &byte)| byte == b'/');
    let verdict = std::iter::once((rest, is_folder))
        .chain(folders_above.map(|(at, _)| (&rest[..at], true)))
        .find_map(|(candidate, as_folder)| ignore_verdict(&patterns, candidate, as_folder));
    Ok(verdict != Some(true))
}
