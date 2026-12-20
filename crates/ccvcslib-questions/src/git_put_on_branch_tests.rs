// codechi:test zut
use super::git_put_on_branch::git_put_on_branch;
use ccvcslib_data::{GitEnvPolicy, OperationLabel, VcsError};
use std::path::Path;

#[test]
fn git_put_on_branch_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-put-on-branch");
    let bad_label = OperationLabel { name: "GIT_DIR".into(), value: "/tmp".into() };
    for (branch, label, message) in [
        ("refs/heads/main", Some(&bad_label), "label not allowed"),
        ("main", None, "not a full ref name"),
    ] {
        assert_eq!(
            git_put_on_branch(GitEnvPolicy::Lifecycle, dir, branch, label),
            Err(VcsError::Failed(message.into())),
            "{branch:?}"
        );
    }
}
