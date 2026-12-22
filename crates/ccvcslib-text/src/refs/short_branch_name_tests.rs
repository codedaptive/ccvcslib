// codechi:test zut
use crate::short_branch_name;
use ccvcslib_data::VcsError;

#[test]
fn short_branch_name_keeps_only_a_branch_ref() {
    let refused = |message: &str| Err(VcsError::Failed(message.into()));
    for (name, answer) in [
        ("refs/heads/main", Ok("main")),
        ("refs/heads/a/b", Ok("a/b")),
        ("main", refused("not a full ref name")),
        ("refs/tags/v1", refused("not a branch ref")),
        ("refs/heads/", refused("not a branch ref")),
        ("refs/heads/-x", refused("not a branch ref")),
        ("refs/heads/a\nb", refused("ref name holds a NUL or line break: \"refs/heads/a\\nb\"")),
    ] {
        assert_eq!(short_branch_name(name), answer, "{name:?}");
    }
}
