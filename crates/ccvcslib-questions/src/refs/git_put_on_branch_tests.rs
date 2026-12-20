// codechi:test zut
use crate::git_put_on_branch;
use ccvcslib_data::{GitEnvPolicy, OperationLabel, VcsError};
use ccvcslib_run_api::ScriptedGitRun;
use std::path::Path;

#[test]
fn git_put_on_branch_refuses_before_any_run() {
    let dir = Path::new("repo");
    let bad_label = OperationLabel { name: "GIT_DIR".into(), value: "/tmp".into() };
    for (branch, label, message) in [
        ("refs/heads/main", Some(&bad_label), "label not allowed"),
        ("main", Some(&bad_label), "label not allowed"),
        ("main", None, "not a full ref name"),
        ("refs/a\0", None, r#"ref name holds a NUL or line break: "refs/a\0""#),
        ("refs/a\n", None, r#"ref name holds a NUL or line break: "refs/a\n""#),
        ("refs/a\r", None, r#"ref name holds a NUL or line break: "refs/a\r""#),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(
            git_put_on_branch(&run, GitEnvPolicy::Lifecycle, dir, branch, label),
            Err(VcsError::Failed(message.into())),
            "{branch:?}"
        );
        assert!(run.asked().is_empty());
    }
}
