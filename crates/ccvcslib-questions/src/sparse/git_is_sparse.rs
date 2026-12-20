use ccvcslib_text::common_dir;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest, GitRun};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_text::index_has_skip_worktree;
use crate::own_git_dir;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_text::repository_hash_length;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::GitFiles;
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
    let args = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-t", "-z", "--", ":/"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let stdout = reply_bytes(run.reply(&GitRequest {
        cwd: dir.into(),
        args: args.into_iter().map(Into::into).collect(),
        policy,
        env: env.into_iter().map(|(key, value)| (key.into(), value.map(Into::into))).collect(),
        stdin: None,
        limit: GitLimit::Bounded,
        control: None,
    })?)?;
    Ok(stdout.split(|&byte| byte == 0).any(|record| record.starts_with(b"S ")))
}
