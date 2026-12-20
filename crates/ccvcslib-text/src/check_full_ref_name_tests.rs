// codechi:test zut
use super::check_full_ref_name::check_full_ref_name;
use ccvcslib_data::VcsError;

#[test]
fn check_full_ref_name_refuses_what_git_may_not_get() {
    let refused = |message: &str| Err(VcsError::Failed(message.into()));
    for (name, answer) in [
        ("refs/heads/main", Ok(())),
        ("main", refused("not a full ref name")),
        ("-refs/heads/main", refused("not a full ref name")),
        ("refs/heads/a\0b", refused("ref name holds a NUL or line break: \"refs/heads/a\\0b\"")),
        ("refs/heads/a\nb", refused("ref name holds a NUL or line break: \"refs/heads/a\\nb\"")),
        ("refs/heads/a\rb", refused("ref name holds a NUL or line break: \"refs/heads/a\\rb\"")),
    ] {
        assert_eq!(check_full_ref_name(name), answer, "{name:?}");
    }
}
