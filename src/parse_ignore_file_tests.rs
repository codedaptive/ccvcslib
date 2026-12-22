// codechi:test zut
use crate::ignore_pattern::IgnorePattern;
use crate::parse_ignore_file::parse_ignore_file;

fn pattern(glob: &[u8], negated: bool, anchored: bool, folder_only: bool) -> IgnorePattern {
    IgnorePattern { glob: glob.to_vec(), negated, anchored, folder_only }
}

#[test]
fn parse_ignore_file_reads_lines_as_git_does() {
    let a = pattern(b"a", false, false, false);
    let b = pattern(b"b", false, false, false);
    let rows: Vec<(&str, &[u8], Vec<IgnorePattern>)> = vec![
        ("empty file", b"", vec![]),
        ("blank lines", b"\n\n", vec![]),
        ("comment", b"# c\n", vec![]),
        ("escaped hash is a pattern", b"\\#a", vec![pattern(b"\\#a", false, false, false)]),
        ("hash after a space is a pattern", b" #a", vec![pattern(b" #a", false, false, false)]),
        ("bang negates", b"!a", vec![pattern(b"a", true, false, false)]),
        ("escaped bang is literal", b"\\!a", vec![pattern(b"\\!a", false, false, false)]),
        ("trailing spaces dropped", b"a   ", vec![a.clone()]),
        ("escaped trailing space kept", b"a\\ ", vec![pattern(b"a\\ ", false, false, false)]),
        ("spaces after an escaped one dropped", b"a\\  ", vec![pattern(b"a\\ ", false, false, false)]),
        ("nothing left", b"   \n!\n/\n", vec![]),
        ("leading slash anchors", b"/a", vec![pattern(b"a", false, true, false)]),
        ("middle slash anchors", b"a/b", vec![pattern(b"a/b", false, true, false)]),
        ("trailing slash is folders only", b"a/", vec![pattern(b"a", false, false, true)]),
        ("both slashes", b"/a/", vec![pattern(b"a", false, true, true)]),
        ("bang, anchored, folders only", b"!/a/b/", vec![pattern(b"a/b", true, true, true)]),
        ("starstar kept", b"a/**", vec![pattern(b"a/**", false, true, false)]),
        ("carriage returns dropped", b"a\r\nb\r\n", vec![a.clone(), b.clone()]),
        ("byte order mark skipped", b"\xEF\xBB\xBFa", vec![a.clone()]),
        ("byte order mark then comment", b"\xEF\xBB\xBF#a", vec![]),
        ("file order kept", b"b\n# x\na\n", vec![b.clone(), a.clone()]),
        ("non-UTF-8 kept as bytes", b"\xff\xfe\n", vec![pattern(b"\xff\xfe", false, false, false)]),
    ];
    for (label, bytes, expected) in rows {
        assert_eq!(parse_ignore_file(bytes), expected, "{label}");
    }
}
