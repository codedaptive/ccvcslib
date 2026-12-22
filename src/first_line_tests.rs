// codechi:test zut
use crate::first_line::first_line;

#[test]
fn first_line_reads_the_line_before_the_first_line_feed_trimmed_at_the_end() {
    let rows: [(&str, &[u8], Option<&str>); 9] = [
        ("one line with a line feed", b"../..\n", Some("../..")),
        ("no line feed", b"/r/.git", Some("/r/.git")),
        ("later lines ignored", b"first\nsecond\n", Some("first")),
        ("trailing whitespace dropped", b"a b \t\r\n", Some("a b")),
        ("leading whitespace kept", b"  x\n", Some("  x")),
        ("empty", b"", None),
        ("empty first line", b"\nsecond\n", None),
        ("only whitespace", b" \t\r\n", None),
        ("not UTF-8", b"\xff\xfe\n", None),
    ];
    for (case, bytes, expected) in rows {
        assert_eq!(first_line(bytes), expected, "{case}");
    }
}
