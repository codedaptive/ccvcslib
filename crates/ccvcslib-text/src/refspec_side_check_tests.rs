// codechi:test zut
use super::refspec_side_check::refspec_side_check;
use ccvcslib_data::VcsError;

#[test]
fn refspec_side_check_refuses_refspec_syntax() {
    let refused = |message: &str| Err(VcsError::Failed(message.into()));
    for (name, answer) in [
        ("refs/heads/main", Ok(())),
        ("refs/heads/feature/x-1", Ok(())),
        ("refs/heads/a:refs/heads/b", refused("ref name not usable in a refspec: refs/heads/a:refs/heads/b")),
        ("refs/heads/*", refused("ref name not usable in a refspec: refs/heads/*")),
        ("^refs/heads/main", refused("ref name not usable in a refspec: ^refs/heads/main")),
        ("refs/heads/a^b", refused("ref name not usable in a refspec: refs/heads/a^b")),
    ] {
        assert_eq!(refspec_side_check(name), answer, "{name:?}");
    }
}
