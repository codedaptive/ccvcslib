// codechi:test zut
use crate::ObjectHeadsCut;
use ccvcslib_data::VcsError;

#[test]
fn batch_frames() {
    for (name, stream, max, heads) in [
        ("longer", &b"a blob 3\nabc\n"[..], 2, vec![b"ab".to_vec()]),
        ("shorter", b"a blob 1\nx\n", u64::MAX, vec![b"x".to_vec()]),
        ("exact", b"a blob 2\nab\n", 2, vec![b"ab".to_vec()]),
        ("empty", b"a blob 0\n\n", 2, vec![vec![]]),
        ("zero", b"a blob 3\nabc\nb blob 1\nx\n", 0, vec![vec![], vec![]]),
        ("repeat", b"a blob 1\nx\na blob 1\nx\n", 1, vec![vec![b'x'], vec![b'x']]),
    ] {
        let mut cut = ObjectHeadsCut::new(max);
        assert_eq!(cut.push(stream), Ok(()), "{name}");
        assert_eq!(cut.finish(), Ok(heads), "{name}");
    }
    let mut boundary = ObjectHeadsCut::new(1);
    assert_eq!(boundary.push(&[b'a'; 1017]), Ok(()));
    assert_eq!(boundary.push(b" blob 0\n\n"), Ok(()));
    assert_eq!(boundary.finish(), Ok(vec![Vec::<u8>::new()]));
    for (name, stream) in [
        ("missing", &b"a missing\n"[..]),
        ("overlong", &[b'a'; 1025]),
        ("not UTF-8", b"\xff blob 1\n"),
        ("missing field", b"a 0\n"),
        ("extra field", b"a blob 0 extra\n"),
        ("empty type", b"a  0\n"),
        ("signed size", b"a blob +1\n"),
        ("overflow", b"a blob 18446744073709551616\n"),
        ("bad trailer", b"a blob 1\nxy"),
    ] {
        let mut cut = ObjectHeadsCut::new(0);
        assert!(matches!(cut.push(stream), Err(VcsError::Failed(e)) if e.message.starts_with("cat-file: ")), "{name}");
    }
    for stream in [&b"a blob"[..], b"a blob 4\nab", b"a blob 2\nab"] {
        let mut cut = ObjectHeadsCut::new(1);
        assert_eq!(cut.push(stream), Ok(()));
        assert!(matches!(cut.finish(), Err(VcsError::Failed(e)) if e.message.starts_with("cat-file: ")), "{stream:?}");
    }
}

#[test]
fn large_body_stays_bounded() {
    let mut cut = ObjectHeadsCut::new(16);
    cut.push(b"a blob 100000\n").unwrap();
    assert!(cut.held() <= 16);
    let mut piece = [b'x'; 1000];
    piece[..16].copy_from_slice(b"0123456789abcdef");
    for _ in 0..100 {
        cut.push(&piece).unwrap();
        assert!(cut.held() <= 16, "held {} bytes", cut.held());
        piece.fill(b'x');
    }
    cut.push(b"\n").unwrap();
    assert!(cut.held() <= 16);
    assert_eq!(cut.finish(), Ok(vec![b"0123456789abcdef".to_vec()]));
}

#[test]
fn every_byte_boundary() {
    let stream = b"abc blob 10\n\xff\0\n1234567\ndef blob 0\n\nghi tree 2\nxy\n";
    let expected = Ok(vec![vec![0xff, 0, b'\n'], vec![], b"xy".to_vec()]);
    for k in 0..=stream.len() {
        let mut cut = ObjectHeadsCut::new(3);
        let result = cut.push(&stream[..k]).and_then(|_| cut.push(&stream[k..])).and_then(|_| cut.finish());
        assert_eq!(result, expected, "split at {k}");
    }
    let mut cut = ObjectHeadsCut::new(3);
    for byte in stream.chunks(1) {
        cut.push(byte).unwrap();
    }
    assert_eq!(cut.finish(), expected);
}
