use crate::parse_tree_entry::parse_tree_entry;
use crate::{Revision, RevisionEntryKind, TreeEntry, VcsError};

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

fn found(id: &str, kind: RevisionEntryKind) -> Option<TreeEntry> {
    Some(TreeEntry { id: Revision(id.to_string()), kind })
}

#[test]
fn parse_tree_entry_answers_the_record_at_the_path() {
    use RevisionEntryKind::{ExecutableFile, File, Folder, Link, NestedRepository};
    let long = "a".repeat(64);
    let rows: Vec<(String, &str, Option<TreeEntry>)> = vec![
        (format!("100644 blob {A}\tfile\0"), "file", found(A, File)),
        (format!("100755 blob {A}\texec\0"), "exec", found(A, ExecutableFile)),
        (format!("120000 blob {A}\tlink\0"), "link", found(A, Link)),
        (format!("160000 commit {A}\tsub\0"), "sub", found(A, NestedRepository)),
        (format!("040000 tree {A}\ta/b\0"), "a/b", found(A, Folder)),
        (format!("100644 blob {long}\tsha256\0"), "sha256", found(&long, File)),
        (format!("100644 blob {A}\tmy naïve 日本.rs"), "my naïve 日本.rs", found(A, File)),
        (format!("100644 blob {A}\tab\0100644 blob {B}\ta*\0"), "a*", found(B, File)),
        (format!("100644 blob {A}\tab\0"), "a", None),
        (String::new(), "absent", None),
    ];
    for (out, path, expected) in rows {
        assert_eq!(parse_tree_entry(out.as_bytes(), path), Ok(expected), "{out:?} at {path:?}");
    }
}

#[test]
fn parse_tree_entry_fails_on_bad_records() {
    for out in [
        b"100644 blob abcd\tfile\0".to_vec(),
        format!("100664 blob {A}\tfile\0").into_bytes(),
        format!("040755 tree {A}\tfile\0").into_bytes(),
    ] {
        let result = parse_tree_entry(&out, "file");
        assert!(matches!(&result, Err(VcsError::Failed(why)) if why.message.starts_with("ls-tree record")), "{out:?}: {result:?}");
    }
}
