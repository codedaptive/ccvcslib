use crate::git_check_tree;
use ccvcslib_run_api::{GitFiles, GitLimit, GitRequest, GitRun, reply_bytes};
use ccvcslib_text::{GIT_READ_CONFIG, path_from_bytes};
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub(crate) fn git_set_index_file(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    env: &[(&str, Option<&str>)],
    config: &[&str],
) -> Result<(), VcsError> {
    git_check_tree(run, policy, dir, tree)?;
    let request = |args: &[&str]| run.reply(&GitRequest::new(dir, &[config, args].concat(), policy, env, None, GitLimit::Unlimited));
    reply_bytes(request(&["read-tree", "--reset", "--end-of-options", &tree.0])?)?;
    if !crate::is_partial_copy(run, policy, dir, env, config, GitLimit::Unlimited)? {
        return Ok(());
    }
    let cdup = reply_bytes(request(&[GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-cdup"]].concat())?)?;
    crate::mark_outside_cone(
        run,
        files,
        policy,
        &dir.join(path_from_bytes(cdup.strip_suffix(b"\n").unwrap_or(&cdup))?),
        env,
        config,
        GitLimit::Unlimited,
        true,
    ).map(drop)
}
