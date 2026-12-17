// codechi:test zut
use crate::bracket_posix_class::bracket_posix_class;

/// A labelled case: the pattern, the index of the item's `[`, the byte asked about, and the expected answer.
type Row = (&'static str, &'static [u8], usize, u8, Option<Option<(bool, usize)>>);

#[test]
fn bracket_posix_class_reads_a_colon_class_item() {
    let rows: &[Row] = &[
        ("digit holds a digit", b"[[:digit:]]", 1, b'7', Some(Some((true, 9)))),
        ("digit misses a letter", b"[[:digit:]]", 1, b'x', Some(Some((false, 9)))),
        ("space holds a tab", b"[[:space:]]", 1, b'\t', Some(Some((true, 9)))),
        ("print holds a space", b"[[:print:]]", 1, b' ', Some(Some((true, 9)))),
        ("print misses a tab", b"[[:print:]]", 1, b'\t', Some(Some((false, 9)))),
        ("upper is case exact", b"[[:upper:]]", 1, b'a', Some(Some((false, 9)))),
        ("item later in the set", b"[a[:alpha:]]", 2, b'q', Some(Some((true, 10)))),
        ("no colon, literal bracket", b"[[ab]", 1, b'[', Some(None)),
        ("empty colon pair, literal bracket", b"[[:]", 1, b'[', Some(None)),
        ("close not after a colon, literal bracket", b"[[:ab]", 1, b'[', Some(None)),
        ("unknown name, malformed", b"[[:bogus:]]", 1, b'b', None),
        ("no close bracket, malformed", b"[[:digit", 1, b'7', None),
    ];
    for (label, glob, at, ch, expected) in rows {
        assert_eq!(bracket_posix_class(glob, *at, *ch), *expected, "{label}");
    }
}
