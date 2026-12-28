// codechi:test zut
use crate::escaped_bytes;

#[test]
fn escaped_bytes_keeps_utf8_and_escapes_each_invalid_byte() {
    for (bytes, expected) in [
        (b"cafe".as_slice(), "cafe"),
        (b"caf\xc3\xa9", "café"),
        (b"caf\xe9", "caf\\xe9"),
        (b"a\x80b", "a\\x80b"),
        (b"x\xe2\x82", "x\\xe2\\x82"),
        (b"\xff", "\\xff"),
    ] {
        assert_eq!(escaped_bytes(bytes), expected, "{bytes:?}");
    }
}
