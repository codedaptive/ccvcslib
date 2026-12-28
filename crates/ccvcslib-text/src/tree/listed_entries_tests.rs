// codechi:test zut
use crate::listed_entries;

#[test]
fn listing_drops_empty_and_whole_working_directory_entries() {
    for input in [b"".as_slice(), b".\0", b"./\0", b"\0.\0./\0\0"] {
        assert_eq!(listed_entries(input), Ok(vec![]), "{input:?}");
    }
    assert_eq!(listed_entries(b"a/\0./\0b.log\0c/d/\0"), Ok(vec!["a/".into(), "b.log".into(), "c/d/".into()]));
}

#[test]
fn listing_preserves_order_and_entry_spelling() {
    for (input, expected) in [
        (b"b\\dir\0a\0b/\0./x\0b\\dir".as_slice(), vec![b"b\\dir".as_slice(), b"a", b"b/", b"./x", b"b\\dir"]),
        (b".\0.//\0./\0././\0", vec![b".//".as_slice(), b"././"]),
        #[cfg(unix)]
        (b"caf\xe9/\0caf\xff\0", vec![b"caf\xe9/".as_slice(), b"caf\xff"]),
    ] {
        let paths = listed_entries(input).unwrap();
        assert_eq!(paths.iter().map(|p| p.as_os_str().as_encoded_bytes()).collect::<Vec<_>>(), expected, "{input:?}");
    }
}
