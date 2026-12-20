// codechi:test zut
use super::git_choose_paths::git_choose_paths;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

#[test]
fn git_choose_paths_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-choose-paths");
    for (paths, message) in [
        (vec!["d", ""], r#"not a usable path: """#),
        (vec!["bad\npath"], r#"not a usable path: "bad\npath""#),
        (vec!["-d"], r#"not a usable path: "-d""#),
    ] {
        let paths: Vec<String> = paths.into_iter().map(String::from).collect();
        assert_eq!(
            git_choose_paths(GitEnvPolicy::Lifecycle, dir, &paths),
            Err(VcsError::Failed(message.into())),
            "{paths:?}"
        );
    }
}
