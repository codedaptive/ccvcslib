// codechi:test zut
//! Unit tests of `refuse_tree_entries`: each refusal, and the entries it lets through.

use super::refuse_tree_entries::refuse_tree_entries;
use ccvcslib_data::RevisionEntryKind::{ExecutableFile, File, Folder, Link, NestedRepository};
use ccvcslib_data::{Revision, RevisionEntryKind, TreeEntryAt, VcsError};

#[test]
fn refuse_tree_entries_refuses_unusable_entries_before_anything_runs() {
    const ID: &str = "0123456789abcdef0123456789abcdef01234567";
    let at = |path: &str, kind: RevisionEntryKind, id: &str| TreeEntryAt { path: path.into(), kind, id: Revision(id.into()) };
    let file = |path: &str| at(path, File, ID);
    // Each row: the entries, then None for Ok or the start of the Failed message: an entry's refusal names its path, an
    // id's is section 1 rule 3's bare "not a revision id".
    let rows: Vec<(&str, Vec<TreeEntryAt>, Option<&str>)> = vec![
        ("empty path", vec![file("")], Some(r#"not a usable entry: """#)),
        ("nul", vec![file("a\0b")], Some(r#"not a usable entry: "a\0b""#)),
        ("leading slash", vec![file("/a")], Some(r#"not a usable entry: "/a""#)),
        ("trailing slash", vec![file("a/")], Some(r#"not a usable entry: "a/""#)),
        ("empty part", vec![file("a//b")], Some(r#"not a usable entry: "a//b""#)),
        ("dot part", vec![file("a/./b")], Some(r#"not a usable entry: "a/./b""#)),
        ("parent part", vec![file("a/../b")], Some(r#"not a usable entry: "a/../b""#)),
        ("folder first", vec![file("a"), file("a/b")], Some(r#"not a usable entry: "a/b""#)),
        ("inner first", vec![file("a/b"), file("a")], Some(r#"not a usable entry: "a/b""#)),
        ("folder kind", vec![at("a", Folder, ID)], Some(r#"not a usable entry: "a""#)),
        ("short id", vec![at("a", File, "abc")], Some("not a revision id")),
        ("non-hex id", vec![at("a", File, &"g".repeat(40))], Some("not a revision id")),
        ("given twice", vec![file("ok"), file("a"), file("a")], Some(r#"not a usable entry: "a""#)),
        ("four kinds", vec![file("f"), at("x", ExecutableFile, ID), at("l", Link, ID), at("n", NestedRepository, ID)], None),
        ("sha256 id", vec![at("a", File, &"a".repeat(64))], None),
        ("dash path", vec![file("-x")], None),
        ("siblings", vec![file("a/b"), file("a/c")], None),
        ("no entries", vec![], None),
    ];
    let mut failed = Vec::new();
    for (label, entries, expected) in rows {
        let answer = refuse_tree_entries(&entries);
        let right = match (expected, &answer) {
            (None, Ok(())) => true,
            (Some(start), Err(VcsError::Failed(failure))) => {
                failure.exit_status.is_none() && failure.message.starts_with(start)
            }
            _ => false,
        };
        if !right {
            failed.push(format!("{label}: {answer:?}"));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
