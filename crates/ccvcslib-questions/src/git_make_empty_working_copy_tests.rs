// codechi:test zit
use super::git_make_empty_working_copy::git_make_empty_working_copy;
use ccvcslib_git_run::TempDir;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

#[test]
fn git_make_empty_working_copy_refuses_before_any_run() {
    // A folder that does not exist as `dir`: a git run there would answer something other than these.
    let dir = Path::new("/nonexistent/ccvcslib-make-empty-working-copy");
    let tmp = TempDir::new("make-empty-working-copy");
    let id = Revision("a".repeat(40));
    let fresh = tmp.join("fresh");
    let existing = tmp.join("existing");
    std::fs::create_dir(&existing).unwrap();
    let orphan = tmp.join("missing/copy");
    for (revision, branch, into, message) in [
        (Revision("abc".into()), None, &fresh, "not a revision id"),
        (id.clone(), Some("feature"), &fresh, "not a full ref name"),
        (id.clone(), Some("refs/tags/x"), &fresh, "not a branch ref"),
        (id.clone(), Some("refs/heads/"), &fresh, "not a branch ref"),
        (id.clone(), Some("refs/heads/-x"), &fresh, "not a branch ref"),
        (id.clone(), None, &existing, "into already exists"),
        (id.clone(), Some("refs/heads/feature"), &orphan, "into's parent does not exist"),
    ] {
        assert_eq!(
            git_make_empty_working_copy(GitEnvPolicy::Lifecycle, dir, into, &revision, branch),
            Err(VcsError::Failed(message.into())),
            "{revision:?} {branch:?} {into:?}"
        );
    }
    assert!(!fresh.exists() && !orphan.exists());
}
