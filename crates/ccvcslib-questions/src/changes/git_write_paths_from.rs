use ccvcslib_run_api::GitRun;
use crate::git_check_tree;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::parse_tree_entry;
use crate::prefetch_missing_blobs;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub fn git_write_paths_from(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[String],
) -> Result<(), VcsError> {
    if let Some(path) = paths.iter().find(|path| path.is_empty() || path.contains('\0')) {
        return Err(VcsError::Failed(format!("not a usable path: {path:?}").into()));
    }
    git_check_tree(run, policy, dir, tree)?;
    if paths.is_empty() {
        return Ok(());
    }
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    refuse_missing(run, policy, dir, tree, paths, &env)?;
    prefetch_missing_blobs(run, policy, dir, tree, paths, &env)?;
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, false, false))?;
    let source = format!("--source={}", tree.0);
    let command = ["restore", "--overlay", &source, "--staged", "--worktree", "--"];
    let args = command.into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    reply_bytes(run.locks_left_after(&locks, || run.reply(&GitRequest::new(dir, &args, policy, &env, None, GitLimit::Unlimited))).0?)
        .map(|_| ())
}

fn refuse_missing(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[String],
    env: &[(&str, Option<&str>)],
) -> Result<(), VcsError> {
    let command = [GIT_READ_CONFIG.as_slice(), &["ls-tree", "-z", &tree.0, "--"]].concat();
    let args = command.into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    let stdout = reply_bytes(run.reply(&GitRequest::new(dir, &args, policy, env, None, GitLimit::Unlimited))?)?;
    for path in paths {
        if parse_tree_entry(&stdout, path)?.is_none() {
            return Err(VcsError::Failed(format!("not in tree: {path}").into()));
        }
    }
    Ok(())
}
