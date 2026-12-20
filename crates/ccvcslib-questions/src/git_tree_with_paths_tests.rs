// codechi:test zut
//! Unit tests of `git_tree_with_paths`' answers before git runs.

use super::git_tree_with_paths::git_tree_with_paths;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_tree_with_paths_answers_before_any_run() {
    // A folder that does not exist: a git run there would answer NotAWorkingCopy, not these.
    let dir = Path::new("/nonexistent/ccvcslib");
    let id = Revision("1".repeat(40));
    let short = Revision("abc".into());
    for (base, from, paths, expected) in [
        (&short, &id, vec![], "not a revision id"),
        (&id, &short, vec![], "not a revision id"),
        (&short, &id, vec!["-x"], "not a revision id"),
    ] {
        let paths = paths.into_iter().map(String::from).collect::<Vec<_>>();
        let answer = git_tree_with_paths(GitEnvPolicy::Lifecycle, dir, base, from, &paths);
        match &answer {
            Err(VcsError::Failed(failure)) => {
                assert_eq!((failure.message.as_str(), failure.exit_status), (expected, None), "{paths:?}");
            }
            _ => panic!("{base:?} {from:?} {paths:?}: {answer:?}"),
        }
    }
}
