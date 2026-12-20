use crate::{git_top_level, path_contents_at, read_request};
use ccvcslib_data::{GitEnvPolicy, UncommittedPath, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitRun};
use ccvcslib_text::{fork_path_order, status_paths, GIT_READ_ENV};
use std::path::Path;

pub fn git_uncommitted_paths(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<UncommittedPath>, VcsError> {
    let args = ["status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames", "--", "."];
    let paths = status_paths(&reply_bytes(run.reply(&read_request(dir, &args, policy))?)?);
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let top = git_top_level(run, policy, dir, &GIT_READ_ENV)?;
    let contents = path_contents_at(
        run, files, policy, &top, &paths.iter().map(Vec::as_slice).collect::<Vec<_>>(),
    )?;
    let mut entries: Vec<UncommittedPath> =
        paths.into_iter().zip(contents).map(|(path, content)| UncommittedPath { path, content }).collect();
    entries.sort_by(|a, b| fork_path_order(&a.path, &b.path));
    Ok(entries)
}
