// codechi:test zut
use crate::tree::ls_tree_record;
use ccvcslib_data::VcsError;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";

type Fields<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str);

type Row<'a> = (Vec<u8>, Result<Fields<'a>, VcsError>);

fn failed(message: &str) -> Result<Fields<'static>, VcsError> {
    Err(VcsError::Failed(message.to_string().into()))
}

#[test]
fn ls_tree_record_splits_or_names_the_record() {
    let mut bad_path = format!("100644 blob {A} 12\tsrc/a").into_bytes();
    bad_path.extend_from_slice(b"\xfe.rs");
    let mut bad_header = b"100644 bl\xffob ".to_vec();
    bad_header.extend_from_slice(format!("{A} 12\tfile").as_bytes());
    let rows: Vec<Row> = vec![
        (format!("100644 blob {A}      12\tsrc/my notes.rs").into_bytes(), Ok(("100644", "blob", A, "12", "src/my notes.rs"))),
        (b"abc tree abcd -\ta\tb".to_vec(), Ok(("abc", "tree", "abcd", "-", "a\tb"))),
        (
            format!("100644 blob {A} 12 file").into_bytes(),
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903 12 file\""),
        ),
        (
            format!("100644 {A} 12\tfile").into_bytes(),
            failed("ls-tree record \"100644 8baef1b4abc478178b004d62031cf7fe6db6f903 12\\tfile\""),
        ),
        (
            format!("100644 blob {A} 12 extra\tfile").into_bytes(),
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903 12 extra\\tfile\""),
        ),
        (b"100644 blob abc\tfile".to_vec(), failed("ls-tree record \"100644 blob abc\\tfile\"")),
        (b"100644 blob abc    \tfile".to_vec(), failed("ls-tree record \"100644 blob abc    \\tfile\"")),
        (b"100644 blob  12\tfile".to_vec(), failed("ls-tree record \"100644 blob  12\\tfile\"")),
        (
            format!("100644 blob {A} 12\t").into_bytes(),
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903 12\\t\""),
        ),
        (
            bad_path,
            failed("ls-tree record \"100644 blob 8baef1b4abc478178b004d62031cf7fe6db6f903 12\\tsrc/a\u{fffd}.rs\""),
        ),
        (
            bad_header,
            failed("ls-tree record \"100644 bl\u{fffd}ob 8baef1b4abc478178b004d62031cf7fe6db6f903 12\\tfile\""),
        ),
    ];
    for (record, expected) in rows {
        assert_eq!(ls_tree_record(&record), expected, "{:?}", String::from_utf8_lossy(&record));
    }
}
