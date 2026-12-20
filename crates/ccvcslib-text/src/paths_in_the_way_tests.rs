// codechi:test zut
use super::paths_in_the_way::paths_in_the_way;

#[test]
fn paths_in_the_way_lists_changed_paths_that_differ_locally_and_the_named_one() {
    let changed = b"d/changed\0d/added\0d/deleted\0";
    for (case, staged, worktree, named, expected) in [
        ("intersection", &b""[..], &b"C d/changed\0C keep\0"[..], "d/changed", vec!["d/changed"]),
        ("union of staged and worktree", b"d/deleted\0", b"? d/added\0", "d/added", vec!["d/added", "d/deleted"]),
        ("named added", b"", b"C d/changed\0", "d/added", vec!["d/added", "d/changed"]),
        ("named already present", b"d/added\0", b"", "d/added", vec!["d/added"]),
        ("sorted and deduped", b"d/deleted\0d/changed\0", b"C d/changed\0C d/deleted\0", "d/changed", vec!["d/changed", "d/deleted"]),
        ("named alone when nothing intersects", b"keep\0", b"? other\0", "d/changed", vec!["d/changed"]),
        ("deleted from disk left out", b"", b"? d/added\0R d/changed\0C d/changed\0", "d/added", vec!["d/added"]),
    ] {
        assert_eq!(paths_in_the_way(changed, staged, worktree, named), expected, "{case}");
    }
}
