//! Unit tests of `git_files_as_tree`'s refusals, which answer before git runs.

use super::git_files_as_tree::git_files_as_tree;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_files_as_tree_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer Unavailable, not these.
    let dir = Path::new("/nonexistent/ccvcslib");
    let id = Revision("1".repeat(40));
    let short = Revision("abc1234".into());
    for (base, excludes, expected) in [
        (&short, vec![], "not a revision id"),
        (&id, vec!["ok".to_string(), String::new()], "not a usable exclude: \"\""),
        (&id, vec!["-x".to_string()], "not a usable exclude: \"-x\""),
        (&id, vec!["a\0b".to_string()], "not a usable exclude: \"a\\0b\""),
    ] {
        let answer = git_files_as_tree(GitEnvPolicy::Lifecycle, dir, base, &excludes);
        let Err(VcsError::Failed(failure)) = &answer else { panic!("{base:?} {excludes:?}: {answer:?}") };
        assert_eq!(failure.exit_status, None, "{answer:?}");
        assert_eq!(failure.message, expected);
    }
}
