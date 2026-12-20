// codechi:test zut
use super::git_add_paths::git_add_paths;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

#[test]
fn git_add_paths_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-add-paths");
    for (paths, message) in [
        (vec!["e", ""], r#"not a usable path: """#),
        (vec!["bad\rpath"], r#"not a usable path: "bad\rpath""#),
        (vec!["--all"], r#"not a usable path: "--all""#),
    ] {
        let paths: Vec<String> = paths.into_iter().map(String::from).collect();
        assert_eq!(
            git_add_paths(GitEnvPolicy::Lifecycle, dir, &paths),
            Err(VcsError::Failed(message.into())),
            "{paths:?}"
        );
    }
}
