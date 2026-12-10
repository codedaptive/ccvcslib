//! Unit tests of `git_commit_tree`'s refusals, which answer before git runs.

use super::git_commit_tree::git_commit_tree;
use super::{GitEnvPolicy, Person, Revision, VcsError};
use std::path::Path;

#[test]
fn git_commit_tree_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer NotAWorkingCopy, not these.
    let dir = Path::new("/nonexistent/ccvcslib-commit-tree");
    let id = Revision("1".repeat(40));
    let short = Revision("abc".into());
    let bad = Person { name: "a<b".into(), email: "e@x".into(), date: "1 +0000".into() };
    for (tree, parents, message, author, committer, expected) in [
        (&short, vec![], "m", None, None, Some("not a revision id")),
        (&id, vec![id.clone(), short.clone()], "m", None, None, Some("not a revision id")),
        (&id, vec![], "m\0", None, None, Some("message contains NUL")),
        (&id, vec![], "m", Some(&bad), None, None),
        (&id, vec![], "m", None, Some(&bad), None),
    ] {
        let answer = git_commit_tree(GitEnvPolicy::Lifecycle, dir, tree, &parents, message, author, committer);
        let Err(VcsError::Failed(failure)) = &answer else { panic!("{tree:?} {parents:?} {message:?}: {answer:?}") };
        assert_eq!(failure.exit_status, None, "{answer:?}");
        if let Some(expected) = expected {
            assert_eq!(failure.message, expected);
        }
    }
}
