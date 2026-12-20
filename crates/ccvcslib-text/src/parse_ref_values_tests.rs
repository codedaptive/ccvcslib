// codechi:test zut
use crate::parse_ref_values::parse_ref_values;
use ccvcslib_data::{RefValue, Revision, VcsError};

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";

/// One case: its name, git's stdout, the separator, and the answer expected.
type Row = (&'static str, Vec<u8>, char, Result<Vec<RefValue>, VcsError>);

fn value(name: &str, id: &str) -> RefValue {
    RefValue { name: name.into(), id: Revision(id.into()) }
}

#[test]
fn parse_ref_values_reads_each_line_in_order_or_refuses_the_output() {
    let listing = format!("{A} refs/heads/main\n{B} refs/tags/v1\n");
    let remote = format!("{A}\tHEAD\n{B}\trefs/tags/v1^{{}}\n");
    let no_newline = format!("{A} refs/heads/main");
    let bad_id = "HEAD refs/heads/main\n".to_string();
    let no_name = format!("{A} \n");
    let tab_where_space_expected = format!("{A}\trefs/heads/main\n");
    let rows: Vec<Row> = vec![
        ("two space lines", listing.into_bytes(), ' ', Ok(vec![value("refs/heads/main", A), value("refs/tags/v1", B)])),
        ("tab lines kept as printed", remote.into_bytes(), '\t', Ok(vec![value("HEAD", A), value("refs/tags/v1^{}", B)])),
        ("empty output", Vec::new(), ' ', Ok(Vec::new())),
        (
            "no final newline",
            no_newline.into_bytes(),
            ' ',
            Err(VcsError::Failed("ref listing without its final newline".into())),
        ),
        ("not UTF-8", b"\xff\n".to_vec(), ' ', Err(VcsError::Failed("ref listing that is not UTF-8".into()))),
        ("bad id", bad_id.into_bytes(), ' ', Err(VcsError::Failed("not a ref line: \"HEAD refs/heads/main\"".into()))),
        ("empty name", no_name.into_bytes(), ' ', Err(VcsError::Failed(format!("not a ref line: \"{A} \"").into()))),
        (
            "wrong separator",
            tab_where_space_expected.into_bytes(),
            ' ',
            Err(VcsError::Failed(format!("not a ref line: \"{A}\\trefs/heads/main\"").into())),
        ),
    ];
    for (case, stdout, separator, expected) in rows {
        assert_eq!(parse_ref_values(&stdout, separator), expected, "{case}");
    }
}
