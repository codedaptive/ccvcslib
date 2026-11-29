//! `git_commit_tree`: one commit object written from a tree, parents, a message and two identities; no ref moves.
//! Its refusals before git runs are covered by git_commit_tree_tests.rs; what git records by
//! tests/vcs/git_vcs_object_writes.rs.

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::is_full_revision_id::is_full_revision_id;
use super::person_env::person_env;
use super::reply_line::reply_line;
use super::{GitEnvPolicy, Person, Revision, VcsError};
use std::path::Path;

const AUTHOR: [&str; 3] = ["GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "GIT_AUTHOR_DATE"];
const COMMITTER: [&str; 3] = ["GIT_COMMITTER_NAME", "GIT_COMMITTER_EMAIL", "GIT_COMMITTER_DATE"];

/// Writes the commit of `tree` with `parents` in order, `message` exactly as given and `author` and `committer`
/// (`person_env` each: a given person's name, email and date set, an absent one's removed so git uses its configured
/// identity and the current date), and answers its id. Refused before git runs (Failed, no exit status): a tree or
/// parent `check_full_revision_id` refuses ("not a revision id"), a refused person (`person_env`), and a message
/// holding NUL ("message contains NUL": git would store the bytes after it, which a `&str` caller cannot mean). One
/// bounded run of `git commit-tree --no-gpg-sign -p <parent>... -F - --end-of-options <tree>` with the message on stdin
/// (commit-tree does no cleanup of it) and `GIT_ENV_STORED`, so git's own checks that the tree and each parent exist
/// and are a tree and commits read the stored objects, not a replace ref's or a graft's. Signing is off since it
/// starts a program other than git, and commit-tree writes only the object, running no hook and touching no ref or
/// index. git's answer must be one full id, else Failed naming what came back; git's own failure is Failed with its
/// exit code, Unavailable when git cannot run.
pub(crate) fn git_commit_tree(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<Revision, VcsError> {
    std::iter::once(tree).chain(parents).try_for_each(check_full_revision_id)?;
    let (author, committer) = (person_env(AUTHOR, author)?, person_env(COMMITTER, committer)?);
    let env = [GIT_ENV_STORED.as_slice(), &author, &committer].concat();
    if message.contains('\0') {
        return Err(VcsError::Failed("message contains NUL".into()));
    }
    let mut args = vec!["commit-tree", "--no-gpg-sign"];
    for parent in parents {
        args.extend(["-p", parent.0.as_str()]);
    }
    args.extend(["-F", "-", "--end-of-options", tree.0.as_str()]);
    let reply = git_run_with_input(dir, &args, policy, &env, Some(message.as_bytes()), GitLimit::Bounded);
    let id = reply_line(reply)?;
    if !is_full_revision_id(&id) {
        return Err(VcsError::Failed(format!("commit-tree answered no commit id: {id:?}").into()));
    }
    Ok(Revision(id))
}
