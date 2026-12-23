// codechi:test zut
use super::paths_once;
use std::path::PathBuf;

#[test]
fn keeps_first_position() {
    for (input, expected) in [
        (vec![], vec![]),
        (vec!["b", "a"], vec!["b", "a"]),
        (vec!["b", "b", "a"], vec!["b", "a"]),
        (vec!["b", "a", "b", "c", "a"], vec!["b", "a", "c"]),
    ] {
        assert_eq!(paths_once(input.iter().map(PathBuf::from).collect()),
            expected.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{input:?}");
    }
}
