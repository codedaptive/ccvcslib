//! `git_commit_tree`: one commit object written from a tree, parents, a message and two identities; no ref moves.
//! Its refusals before git runs are covered by commit_tree_refusals_tests.rs and git_commit_tree_tests.rs; what git
//! records by tests/vcs/git_vcs_object_writes.rs.

use super::commit_tree_command::commit_tree_command;
use super::commit_tree_id::commit_tree_id;
use super::commit_tree_refusals::commit_tree_refusals;
use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::{GitEnvPolicy, Person, Revision, VcsError};
use std::path::Path;

/// Writes the commit of `tree` with `parents` in order, `message` exactly as given and `author` and `committer`
/// (`person_env` each: a given person's name, email and date set, an absent one's removed so git uses its configured
/// identity and the current date), and answers its id. Refused before git runs by `commit_tree_refusals` (Failed, no
/// exit status: a tree or parent that is not a full id, a refused person, a message holding NUL). One bounded run of
/// `commit_tree_command` unsigned, `git commit-tree --no-gpg-sign -p <parent>... -F - --end-of-options <tree>`, with
/// the message on stdin (commit-tree does no cleanup of it) and `GIT_ENV_STORED`, so git's own checks that the tree
/// and each parent exist and are a tree and commits read the stored objects, not a replace ref's or a graft's.
/// Signing is off here (`--no-gpg-sign`); question 90 signs the same commit when git's configuration says commits are
/// signed, and commit-tree writes only the object, running no hook and touching no ref or index. git's answer must be
/// one full id, else Failed naming what came back (`commit_tree_id`); git's own failure is Failed with its exit code,
/// Unavailable when there is no git, Failed when git cannot be started.
pub(crate) fn git_commit_tree(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<Revision, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    let (args, env) = commit_tree_command(tree, parents, author, committer, false)?;
    commit_tree_id(git_run_with_input(dir, &args, policy, &env, Some(message.as_bytes()), GitLimit::Bounded))
}
