// codechi:test zut
use super::git_push_refs::git_push_refs;
use crate::{GitEnvPolicy, OperationLabel, PushCheck, RefPush, Revision, VcsError};
use std::path::Path;

#[test]
fn git_push_refs_answers_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-push-refs");
    let good = RefPush {
        local: Some(Revision("1111111111111111111111111111111111111111".into())),
        remote_ref: "refs/heads/a".into(),
        check: PushCheck::MustNotExist,
    };
    let bad_label = OperationLabel { name: "PATH".into(), value: "/tmp".into() };
    let policy = GitEnvPolicy::Lifecycle;
    let refused = |message: &str| Err(VcsError::Failed(message.into()));
    assert_eq!(git_push_refs(policy, dir, "origin", &[], Some(&bad_label), false), Ok(vec![]), "empty, refused label");
    assert_eq!(
        git_push_refs(policy, dir, "origin", std::slice::from_ref(&good), Some(&bad_label), false),
        refused("label not allowed"),
        "refused label"
    );
    assert_eq!(git_push_refs(policy, dir, "-x", &[good], None, false), refused("not a usable remote name"), "refused remote");
}
