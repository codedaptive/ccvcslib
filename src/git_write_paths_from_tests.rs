use super::git_write_paths_from::git_write_paths_from;
use crate::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_write_paths_from_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-write-paths-from");
    let full = "a".repeat(40);
    for (tree, paths, message) in [
        ("abc123", vec!["file"], "not a revision id"),
        ("abc123", vec![], "not a revision id"),
        (full.as_str(), vec!["file", ""], "not a usable path: \"\""),
        (full.as_str(), vec!["-p"], "not a usable path: \"-p\""),
        (full.as_str(), vec!["a\0b"], "not a usable path: \"a\\0b\""),
    ] {
        let paths: Vec<String> = paths.into_iter().map(String::from).collect();
        assert_eq!(
            git_write_paths_from(GitEnvPolicy::Lifecycle, dir, &Revision(tree.into()), &paths),
            Err(VcsError::Failed(message.into())),
            "{tree:?} {paths:?}"
        );
    }
}
