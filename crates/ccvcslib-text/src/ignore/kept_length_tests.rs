// codechi:test zut
use super::kept_length;

#[test]
fn kept_length_trims_only_unescaped_trailing_spaces() {
    let rows: &[(&[u8], usize, &[u8])] = &[
        (b"abc  ", 3, b"abc"),
        (b"ab\\ ", 4, b"ab\\ "),
        (b"abc", 3, b"abc"),
        (b"   ", 0, b""),
        (b"", 0, b""),
        (b"a\\\\ ", 3, b"a\\\\"),
        (b"ab\\", 3, b"ab\\"),
    ];
    for &(line, n, expected_slice) in rows {
        assert_eq!(kept_length(line), n, "{line:?}");
        assert_eq!(&line[..n], expected_slice, "{line:?}");
    }
}
