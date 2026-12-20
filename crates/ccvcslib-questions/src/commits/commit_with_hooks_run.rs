use super::{commit_hook_refusal, hook_request, read_hooked_message};
use ccvcslib_data::{CommitHook, GitEnvPolicy, HooksRun, Revision, VcsError};
use ccvcslib_git_run::{git_check_tree, git_set_index_file, reply_tree_id, RunFolder, TempIndex};
use ccvcslib_run_api::{reply_bytes, reply_line, GitFiles, GitLimit, GitRun};
use ccvcslib_text::{GIT_ENV_STORED, GIT_NO_HOOKS};
use std::path::Path;

pub(crate) fn commit_with_hooks_run(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    message: &str,
) -> Result<HooksRun, VcsError> {
    let index = TempIndex::make()?;
    let pairs = index.env();
    let env = [GIT_ENV_STORED.as_slice(), &pairs].concat();
    set_private_index(run, policy, dir, tree, &env)?;
    let pre_commit = ["hook", "run", "--ignore-missing", "pre-commit"];
    if let Some(refused) = commit_hook_refusal(run, policy, dir, CommitHook::PreCommit, &pre_commit, &pairs)? {
        return Ok(refused);
    }
    let folder = RunFolder::make()?;
    let path = folder.path().join("message");
    let Some(file) = path.to_str() else {
        return Err(VcsError::Failed(format!("temporary message path is not UTF-8: {}", path.display()).into()));
    };
    files.write(&path, message.as_bytes())
        .map_err(|error| VcsError::Failed(format!("cannot write the message file: {error}").into()))?;
    let commit_msg = ["hook", "run", "--ignore-missing", "commit-msg", "--", file];
    if let Some(refused) = commit_hook_refusal(run, policy, dir, CommitHook::CommitMsg, &commit_msg, &pairs)? {
        return Ok(refused);
    }
    let hooked = read_hooked_message(files, &path)?;
    let hooked_tree = reply_tree_id(run.reply(&hook_request(
        policy, dir, &["-c", GIT_NO_HOOKS, "write-tree"], &env, GitLimit::BoundedWrite,
    ))?)?;
    Ok(HooksRun::Hooked { tree: hooked_tree, message: hooked })
}

fn set_private_index(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    env: &[(&str, Option<&str>)],
) -> Result<(), VcsError> {
    let reply = |args: &[&str]| run.reply(&hook_request(policy, dir, args, env, GitLimit::Unlimited));
    if reply_line(reply(&["rev-parse", "--is-bare-repository"])?)? != "true" {
        return git_set_index_file(policy, dir, tree, env, &["-c", GIT_NO_HOOKS]);
    }
    git_check_tree(policy, dir, tree)?;
    reply_bytes(reply(&["-c", GIT_NO_HOOKS, "read-tree", "--end-of-options", &tree.0])?).map(drop)
}
