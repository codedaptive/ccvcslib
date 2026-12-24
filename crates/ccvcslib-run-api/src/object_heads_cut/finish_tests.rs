// codechi:test zut
use crate::ObjectHeadsCut;
use ccvcslib_data::VcsError;

#[test]
fn finish_rejects_incomplete_stream() {
    for (name, stream) in [
        ("unfinished header", &b"a blob"[..]),
        ("unfinished body", b"a blob 4\nab"),
        ("missing trailer", b"a blob 2\nab"),
    ] {
        let mut cut = ObjectHeadsCut::new(1);
        assert_eq!(cut.push(stream), Ok(()), "{name}");
        assert!(matches!(cut.finish(), Err(VcsError::Failed(e)) if e.message == "cat-file: incomplete stream"), "{name}");
    }
}
