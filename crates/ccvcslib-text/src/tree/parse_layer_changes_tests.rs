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
    ] {
        assert_eq!(parse_layer_changes(&bytes), Ok(expected), "{bytes:?}");
    }
    for (header, suffix, tail) in [
        (format!(":100644 100644 {A} {B} R"), b"\0x\0".as_slice(), "\\0x\""),
        (format!("100644 100644 {A} {B} M"), b"\0x\0", "\\0x\""),
        (format!(":bad 100644 {A} {B} M"), b"\0x\0", "\\0x\""),
        (format!(":100644 100644 {A} bad M"), b"\0x\0", "\\0x\""),
        (format!("{modified} extra"), b"\0x\0", "\\0x\""),
        (added, b"\0\0", "\\0\""),
        (modified.clone(), b"\0caf\xff\0", "\\0caf\u{fffd}\""),
        (modified.clone(), b"\xff\0x\0", "\\0x\""),
        (modified, b"\0x", "\\0x\""),
        (deleted, b"", "D\""),
    ] {
        let result = parse_layer_changes(&[header.as_bytes(), suffix].concat());
        assert!(
            matches!(&result, Err(VcsError::Failed(why)) if why.message.contains(&header) && why.message.contains(tail)),
            "{result:?}"
        );
    }
}
