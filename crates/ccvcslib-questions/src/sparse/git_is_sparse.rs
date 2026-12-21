use crate::{own_git_dir, read_request};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitRun};
use ccvcslib_text::{common_dir, index_has_skip_worktree, repository_hash_length};
use std::io::ErrorKind;
use std::path::Path;

pub fn git_is_sparse(run: &impl GitRun, files: &impl GitFiles, policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let Some(git_dir) = own_git_dir(files, dir) else { return git_read(run, policy, dir) };
    match files.read_bytes(&git_dir.join("index")) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Ok(index) => file_answer(files, &git_dir, &index).map_or_else(|| git_read(run, policy, dir), Ok),
        Err(_) => git_read(run, policy, dir),
    }
}

fn file_answer(files: &impl GitFiles, git_dir: &Path, index: &[u8]) -> Option<bool> {
    let common = match files.read_bytes(&git_dir.join("commondir")) {
        Err(error) if error.kind() == ErrorKind::NotFound => git_dir.to_path_buf(),
        Ok(bytes) => common_dir(git_dir, &bytes)?,
        Err(_) => return None,
    };
    let hash_len = repository_hash_length(&files.read_bytes(&common.join("config")).ok()?)?;
    index_has_skip_worktree(index, hash_len)
}

fn git_read(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let stdout = reply_bytes(run.reply(&read_request(dir, &["ls-files", "-t", "-z", "--", ":/"], policy))?)?;
    Ok(stdout.split(|&byte| byte == 0).any(|record| record.starts_with(b"S ")))
}
