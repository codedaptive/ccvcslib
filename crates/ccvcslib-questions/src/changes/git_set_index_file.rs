use ccvcslib_run_api::GitRun;
use crate::git_check_tree;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_git_run::is_partial_copy;
use ccvcslib_git_run::mark_outside_cone;
use ccvcslib_text::path_from_bytes;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub(crate) fn git_set_index_file(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    env: &[(&str, Option<&str>)],
    config: &[&str],
) -> Result<(), VcsError> {
    git_check_tree(run, policy, dir, tree)?;
    let request = |args: &[&str]| run.reply(&crate::git_request(dir, &[config, args].concat(), policy, env, None, GitLimit::Unlimited));
    reply_bytes(request(&["read-tree", "--reset", "--end-of-options", &tree.0])?)?;
    if !is_partial_copy(policy, dir, env, config, GitLimit::Unlimited)? {
        return Ok(());
    }
    let cdup = reply_bytes(request(&[GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-cdup"]].concat())?)?;
    mark_outside_cone(
        policy,
        &dir.join(path_from_bytes(cdup.strip_suffix(b"\n").unwrap_or(&cdup))?),
        env,
        config,
        GitLimit::Unlimited,
        true,
    )
}
