// codechi:test zut
use crate::parse_tree_listing;
use ccvcslib_data::{RevisionEntry, RevisionEntryKind, VcsError};

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const C: &str = "1f7391f92b6a3792204e07e99f71f643cc35e7e1";
const D: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

#[test]
fn parse_tree_listing_reads_records_in_order() {
    use RevisionEntryKind::{ExecutableFile, File, Link, NestedRepository};
    let rows: Vec<(Vec<u8>, Vec<RevisionEntry>)> = vec![
        (
            format!("100644 blob {A}      12\tsrc/a.rs\x00100755 blob {B}       0\tbin/run\x00120000 blob {C}       8\tlink\x00160000 commit {D}       -\tsub\0").into_bytes(),
            vec![
                RevisionEntry::new(File, A, "src/a.rs").with_size(Some(12)),
                RevisionEntry::new(ExecutableFile, B, "bin/run").with_size(Some(0)),
                RevisionEntry::new(Link, C, "link").with_size(Some(8)),
                RevisionEntry::new(NestedRepository, D, "sub"),
            ],
        ),
        (
            format!("100644 blob {A}      12\tdocs/my notes.txt\x00100644 blob {B}       0\tsrc/naïve_日本.rs\0").into_bytes(),
            vec![RevisionEntry::new(File, A, "docs/my notes.txt").with_size(Some(12)), RevisionEntry::new(File, B, "src/naïve_日本.rs").with_size(Some(0))],
        ),
        (format!("100644 blob {A} 4294967296\ta.txt").into_bytes(), vec![RevisionEntry::new(File, A, "a.txt").with_size(Some(4_294_967_296))]),
        (
            b"100644 blob abc123 4\tcaf\xe9\0".to_vec(),
            vec![RevisionEntry::new(File, "abc123", "caf\u{fffd}")
                .with_size(Some(4))
                .with_path_bytes(b"caf\xe9".to_vec())],
        ),
        (Vec::new(), vec![]),
    ];
    for (out, expected) in rows {
        assert_eq!(parse_tree_listing(&out), Ok(expected), "{out:?}");
    }
}

#[test]
fn parse_tree_listing_fails_on_bad_records() {
    for out in [
        format!("100644 blob {A} -\ta.txt\0").into_bytes(),
        format!("120000 blob {A} -\tlink\0").into_bytes(),
        format!("100755 blob {A} 12a\trun\0").into_bytes(),
        format!("100644 blob {A} +12\ta.txt\0").into_bytes(),
        format!("100644 blob {A} 99999999999999999999\ta.txt\0").into_bytes(),
        format!(" blob {A}      12\ta.txt\0").into_bytes(),
        format!("040000 tree {A}      12\tdir\0").into_bytes(),
        format!("100664 blob {A}      12\ta.txt\0").into_bytes(),
        format!("abc blob {A}      12\ta.txt\0").into_bytes(),
    ] {
        let result = parse_tree_listing(&out);
        assert!(matches!(&result, Err(VcsError::Failed(why)) if why.message.starts_with("ls-tree record")), "{out:?}: {result:?}");
    }
}
