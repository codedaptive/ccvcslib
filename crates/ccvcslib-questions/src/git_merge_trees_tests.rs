// codechi:test zut
//! Unit tests of `git_merge_trees`' refusals, which answer before git runs.

use super::git_merge_trees::git_merge_trees;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use std::path::Path;

#[test]
fn git_merge_trees_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer NotAWorkingCopy, not these.
    let dir = Path::new("/nonexistent/ccvcslib");
    let (id, short) = (Revision("1".repeat(40)), Revision("abc".into()));
    for (ours, theirs, base, attributes_from) in [
        (&short, &id, None, &id),
        (&id, &short, None, &id),
        (&id, &id, Some(&short), &id),
        (&id, &id, None, &short),
    ] {
        assert_eq!(
            git_merge_trees(GitEnvPolicy::Lifecycle, dir, ours, theirs, base, attributes_from),
            Err(VcsError::Failed(VcsFailure::new("not a revision id", None))),
            "{ours:?} {theirs:?} {base:?} {attributes_from:?}"
        );
    }
}
