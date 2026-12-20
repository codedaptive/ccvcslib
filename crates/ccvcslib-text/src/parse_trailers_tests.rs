// codechi:test zut
use crate::parse_trailers::parse_trailers;
use ccvcslib_data::VcsError;

/// One case: its name, git's stdout, and the answer expected.
type Row = (&'static str, &'static [u8], Result<Vec<(&'static str, &'static str)>, VcsError>);

#[test]
fn parse_trailers_splits_each_line_at_its_first_separator_or_refuses_the_output() {
    let rows: Vec<Row> = vec![
        ("two in order", b"Key: v folded\nOther: w\n", Ok(vec![("Key", "v folded"), ("Other", "w")])),
        ("empty value", b"Key: \nOther: w\n", Ok(vec![("Key", ""), ("Other", "w")])),
        ("separator in value", b"Link: see: here\n", Ok(vec![("Link", "see: here")])),
        ("no trailers", b"", Ok(vec![])),
        ("no separator", b"Key: v\nloose\n", Err(VcsError::Failed("not a trailer line: \"loose\"".into()))),
        ("not UTF-8", b"Key: \xff\n", Err(VcsError::Failed("answer is not UTF-8".into()))),
    ];
    for (case, stdout, expected) in rows {
        let expected = expected.map(|pairs| pairs.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
        assert_eq!(parse_trailers(stdout), expected, "{case}");
    }
}
