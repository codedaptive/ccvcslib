use ccvcslib_text::commit_tree_refusals;
use super::commit_with_hooks_run;
use ccvcslib_run_api::{GitFiles, GitRun};
use crate::git_commit_tree;
use ccvcslib_data::HooksRun;
use ccvcslib_data::{GitEnvPolicy, HookedCommit, Person, Revision, VcsError};
use std::path::Path;

#[expect(clippy::too_many_arguments, reason = "the commit question plus policy, runner and files")]
pub fn git_commit_with_hooks(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<HookedCommit, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    match commit_with_hooks_run(run, files, policy, dir, tree, message)? {
        HooksRun::Hooked { tree, message } => {
            let commit = git_commit_tree(&ccvcslib_git_run::RealGitRun, policy, dir, &tree, parents, &message, author, committer)?;
            Ok(HookedCommit::Committed { commit, message })
        }
        HooksRun::Refused { hook, exit, output } => Ok(HookedCommit::Refused { hook, exit, output }),
    }
}
