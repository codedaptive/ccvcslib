// codechi:test zut
use crate::ObjectHeadsCut;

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
