// codechi:test zut
use super::git_move_refs::git_move_refs;
use ccvcslib_data::{Expected, GitEnvPolicy, MoveRefsOutcome, OperationLabel, RefMove, Revision, VcsError};
use std::path::Path;

#[test]
fn git_move_refs_answers_before_any_run() {
    // A folder that does not exist: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-move-refs");
    let good = RefMove {
        name: "refs/heads/a".into(),
        expected: Expected::MustNotExist,
        new: Some(Revision("1111111111111111111111111111111111111111".into())),
    };
    let bad_input = RefMove { name: "main".into(), ..good.clone() };
    let bad_label = OperationLabel { name: "PATH".into(), value: "/tmp".into() };
    let policy = GitEnvPolicy::Lifecycle;
    assert_eq!(git_move_refs(policy, dir, &[], None), Ok(MoveRefsOutcome::Moved), "empty");
    assert_eq!(git_move_refs(policy, dir, &[], Some(&bad_label)), Ok(MoveRefsOutcome::Moved), "empty, refused label");
    assert_eq!(
        git_move_refs(policy, dir, &[bad_input], None),
        Err(VcsError::Failed("not a full ref name".into())),
        "refused input"
    );
    assert_eq!(
        git_move_refs(policy, dir, &[good], Some(&bad_label)),
        Err(VcsError::Failed("label not allowed".into())),
        "refused label"
    );
}
