//! Unit tests of `git_tree_with_paths`' answers before git runs.

use super::git_tree_with_paths::git_tree_with_paths;
use super::{GitEnvPolicy, Revision, TreeWithPathsOutcome, TreeWithPathsRefusal, VcsError};
use std::path::Path;

#[test]
fn git_tree_with_paths_answers_before_any_run() {
    // A folder that does not exist: a git run there would answer Unavailable, not these.
    let dir = Path::new("/nonexistent/ccvcslib");
    let id = Revision("1".repeat(40));
    let short = Revision("abc".into());
    let refused = |refusal| Ok(TreeWithPathsOutcome::Refused(refusal));
    for (base, from, paths, expected) in [
        (&short, &id, vec![], Err("not a revision id")),
        (&id, &short, vec![], Err("not a revision id")),
        (&short, &id, vec!["-x"], Err("not a revision id")),
        (&id, &id, vec!["-x"], refused(TreeWithPathsRefusal::Unusable { path: "-x".into() })),
    ] {
        let paths = paths.into_iter().map(String::from).collect::<Vec<_>>();
        let answer = git_tree_with_paths(GitEnvPolicy::Lifecycle, dir, base, from, &paths);
        match (&answer, expected) {
            (Err(VcsError::Failed(failure)), Err(message)) => {
                assert_eq!((failure.message.as_str(), failure.exit_status), (message, None), "{paths:?}");
            }
            (Ok(outcome), Ok(expected)) => assert_eq!(outcome, &expected, "{paths:?}"),
            _ => panic!("{base:?} {from:?} {paths:?}: {answer:?}"),
        }
    }
}
