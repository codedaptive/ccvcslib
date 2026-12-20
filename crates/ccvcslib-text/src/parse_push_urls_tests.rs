// codechi:test zut
use crate::parse_push_urls::parse_push_urls;
use ccvcslib_data::VcsError;

/// One case: its name, git's stdout, and the answer expected.
type Row = (&'static str, &'static [u8], Result<Vec<String>, VcsError>);

#[test]
fn parse_push_urls_keeps_each_line_exactly_or_refuses_the_output() {
    let rows: Vec<Row> = vec![
        ("one url", b"/srv/a.git\n", Ok(vec!["/srv/a.git".into()])),
        ("two in order", b"ssh://b\nhttps://a\n", Ok(vec!["ssh://b".into(), "https://a".into()])),
        ("CR kept", b"https://a\r\n", Ok(vec!["https://a\r".into()])),
        ("empty", b"", Ok(Vec::new())),
        ("no final newline", b"https://a", Err(VcsError::Failed("remote URLs without their final newline".into()))),
        ("not UTF-8", b"https://\xff\n", Err(VcsError::Failed("remote URLs that are not UTF-8".into()))),
    ];
    for (case, stdout, expected) in rows {
        assert_eq!(parse_push_urls(stdout), expected, "{case}");
    }
}
