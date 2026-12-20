// codechi:test zut
use crate::ls_tree_record::ls_tree_record;
use ccvcslib_data::VcsError;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";

/// The fields a record splits into: mode, kind, object id and path.
type Fields<'a> = (&'a str, &'a str, &'a str, &'a str);

/// A raw ls-tree record and what `ls_tree_record` should answer for it.
type Row<'a> = (Vec<u8>, Result<Fields<'a>, VcsError>);

fn failed(message: &str) -> Result<Fields<'static>, VcsError> {
    Err(VcsError::Failed(message.to_string().into()))
}

#[test]
fn ls_tree_record_splits_or_names_the_record() {
    let mut bad_path = format!("100644 blob {A}\tsrc/a").into_bytes();
    bad_path.extend_from_slice(b"\xfe.rs");
    let mut bad_header = b"100644 bl\xffob ".to_vec();
    bad_header.extend_from_slice(format!("{A}\tfile").as_bytes());
    let rows: Vec<Row> = vec![
        (format!("100644 blob {A}\tsrc/my notes.rs").into_bytes(), Ok(("100644", "blob", A, "src/my notes.rs"))),
        (b"abc tree abcd\ta\tb".to_vec(), Ok(("abc", "tree", "abcd", "a\tb"))),
        (
            format!("100644 blob {A} file").into_bytes(),
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903 file\""),
        ),
        (
            format!("100644 {A}\tfile").into_bytes(),
            failed("ls-tree record \"100644 8baef1b4abc478178b004d62031cf7fe6db6f903\\tfile\""),
        ),
        (
            format!("100644 blob {A} extra\tfile").into_bytes(),
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903 extra\\tfile\""),
        ),
        (b"100644 blob \tfile".to_vec(), failed("ls-tree record \"100644 blob \\tfile\"")),
        (
            format!("100644 blob {A}\t").into_bytes(),
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903\\t\""),
        ),
        (
            bad_path,
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903\\tsrc/a\u{fffd}.rs\""),
        ),
        (
            bad_header,
            failed("ls-tree record \"100644 bl\u{fffd}ob 8baef1b4abc478178b004d62031cf7fe6db6f903\\tfile\""),
        ),
    ];
    for (record, expected) in rows {
        assert_eq!(ls_tree_record(&record), expected, "{:?}", String::from_utf8_lossy(&record));
    }
}
