// codechi:test zut
use crate::ls_tree_record_bytes::ls_tree_record_bytes;
use ccvcslib_data::VcsError;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";

/// A record's fields as `ls_tree_record_bytes` answers them: mode, type, id, path bytes.
type Fields<'a> = (&'a str, &'a str, &'a str, &'a [u8]);

#[test]
fn ls_tree_record_bytes_splits_the_record() {
    let mut latin = format!("100644 blob {A}\t").into_bytes();
    latin.extend_from_slice(b"caf\xe9");
    let rows: Vec<(Vec<u8>, Fields)> = vec![
        (format!("100644 blob {A}\tsrc/a.rs").into_bytes(), ("100644", "blob", A, b"src/a.rs")),
        (latin, ("100644", "blob", A, b"caf\xe9")),
        (b"040000 tree abcd\tmy dir\tx".to_vec(), ("040000", "tree", "abcd", b"my dir\tx")),
    ];
    for (record, expected) in rows {
        assert_eq!(ls_tree_record_bytes(&record), Ok(expected), "{:?}", String::from_utf8_lossy(&record));
    }
}

#[test]
fn ls_tree_record_bytes_names_a_bad_record() {
    let rows: [(&[u8], &str); 6] = [
        (b"100644 blob abcd file", "ls-tree record \"100644 blob abcd file\""),
        (b"100644 abcd\tfile", "ls-tree record \"100644 abcd\\tfile\""),
        (b"100644 blob abcd extra\tfile", "ls-tree record \"100644 blob abcd extra\\tfile\""),
        (b"100644 blob \tfile", "ls-tree record \"100644 blob \\tfile\""),
        (b"100644 blob abcd\t", "ls-tree record \"100644 blob abcd\\t\""),
        (b"100644 bl\xffob abcd\tfile", "ls-tree record \"100644 bl\u{fffd}ob abcd\\tfile\""),
    ];
    for (record, message) in rows {
        assert_eq!(ls_tree_record_bytes(record), Err(VcsError::Failed(message.to_string().into())), "{message}");
    }
}
