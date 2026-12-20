// codechi:test zut
use super::update_refs_input::update_refs_input;
use ccvcslib_data::{Expected, RefMove, Revision, VcsError, VcsFailure};

const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";

fn movement(name: &str, expected: Expected, new: Option<&str>) -> RefMove {
    RefMove { name: name.into(), expected, new: new.map(|id| Revision(id.into())) }
}

fn at(id: &str) -> Expected {
    Expected::At(Revision(id.into()))
}

#[test]
fn update_refs_input_writes_the_z_commands_and_refuses_before_git() {
    let moves = [
        movement("refs/heads/a", Expected::MustNotExist, Some(NEW)),
        movement("refs/heads/b", at(OLD), Some(NEW)),
        movement("refs/heads/c", at(OLD), None),
    ];
    let expected: &[u8] = b"create refs/heads/a\x002222222222222222222222222222222222222222\x00\
update refs/heads/b\x002222222222222222222222222222222222222222\x001111111111111111111111111111111111111111\x00\
delete refs/heads/c\x001111111111111111111111111111111111111111\x00";
    assert_eq!(update_refs_input(&moves), Ok(expected.to_vec()), "three commands");
    assert_eq!(update_refs_input(&[]), Ok(Vec::new()), "no moves");

    let refused = |message: &str| Err(VcsError::Failed(VcsFailure::new(message, None)));
    for (moves, answer) in [
        (vec![movement("heads/a", Expected::MustNotExist, Some(NEW))], refused("not a full ref name")),
        (vec![movement("refs/heads/a", Expected::MustNotExist, Some("abc"))], refused("not a revision id")),
        (vec![movement("refs/heads/a", at("abc"), Some(NEW))], refused("not a revision id")),
        (vec![movement("refs/heads/a", at("abc"), None)], refused("not a revision id")),
        (vec![movement("refs/heads/a", at(OLD), Some(NEW)), movement("refs/heads/a", at(OLD), None)],
         refused("ref given twice: refs/heads/a")),
        (vec![movement("refs/heads/a", Expected::MustNotExist, None)],
         refused("nothing to delete: refs/heads/a must not exist")),
    ] {
        assert_eq!(update_refs_input(&moves), answer, "{moves:?}");
    }
}
