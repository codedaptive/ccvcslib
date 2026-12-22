use super::read_all;

#[test]
fn reads_every_byte_to_the_end() {
    for input in [&b"a\0\xff"[..], b""] {
        assert_eq!(read_all(input).unwrap(), input, "{input:?}");
    }
}
