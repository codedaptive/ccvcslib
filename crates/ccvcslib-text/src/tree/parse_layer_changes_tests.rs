// codechi:test zut
use crate::parse_layer_changes;
use ccvcslib_data::{LayerChange, LayerChangeKind::*, Revision, VcsError};

const ZERO: &str = "0000000000000000000000000000000000000000";
const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn lineage_changes_read_raw_records() {
    let added = format!(":000000 100644 {ZERO} {B} A");
    let deleted = format!(":100644 000000 {A} {ZERO} D");
    let modified = format!(":100644 100644 {A} {B} M");
    let mut invalid_path = format!("{modified}\0").into_bytes();
    invalid_path.extend_from_slice(b"caf\xff\0");
    for (bytes, expected) in [
        (vec![], vec![]),
        (format!("{deleted}\0old\0{added}\0new\0").into_bytes(), vec![
            LayerChange { path: "old".into(), kind: Deleted, blob: None },
            LayerChange { path: "new".into(), kind: Added, blob: Some(Revision(B.into())) },
        ]),
        (format!("{modified}\0dir/a\nb\0").into_bytes(), vec![
            LayerChange { path: "dir/a\nb".into(), kind: Modified, blob: Some(Revision(B.into())) },
        ]),
        (format!(":100644 120000 {A} {B} T\0link\0").into_bytes(), vec![
            LayerChange { path: "link".into(), kind: Modified, blob: Some(Revision(B.into())) },
        ]),
        (invalid_path, vec![LayerChange { path: "caf�".into(), kind: Modified, blob: Some(Revision(B.into())) }]),
    ] {
        assert_eq!(parse_layer_changes(&bytes), Ok(expected), "{bytes:?}");
    }
    for (header, suffix) in [
        (format!(":100644 100644 {A} {B} R"), "\0x\0"),
        (format!("100644 100644 {A} {B} M"), "\0x\0"),
        (format!(":bad 100644 {A} {B} M"), "\0x\0"),
        (format!(":100644 100644 {A} bad M"), "\0x\0"),
        (format!("{modified} extra"), "\0x\0"),
        (added, "\0\0"),
        (modified, "\0x"),
        (deleted, ""),
    ] {
        let result = parse_layer_changes(format!("{header}{suffix}").as_bytes());
        assert!(matches!(&result, Err(VcsError::Failed(why)) if why.message.contains(&header)), "{result:?}");
    }
}
