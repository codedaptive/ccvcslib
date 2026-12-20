use crate::{git_top_level, path_contents_at};
use ccvcslib_data::{GitEnvPolicy, UncommittedPath, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{fork_path_order, status_paths, GIT_ENV_STORED, GIT_READ_CONFIG, GIT_READ_ENV};
use std::path::Path;

pub fn git_uncommitted_paths(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<UncommittedPath>, VcsError> {
    let args = ["status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames", "--", "."];
    let reply = run.reply(&GitRequest {
        cwd: dir.into(),
        args: GIT_READ_CONFIG.into_iter().chain(args).map(Into::into).collect(),
        policy,
        env: GIT_ENV_STORED.into_iter().chain(GIT_READ_ENV)
            .map(|(k, v)| (k.into(), v.map(Into::into))).collect(),
        stdin: None,
        limit: GitLimit::Bounded,
        control: None,
    })?;
    let paths = status_paths(&reply_bytes(reply)?);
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
