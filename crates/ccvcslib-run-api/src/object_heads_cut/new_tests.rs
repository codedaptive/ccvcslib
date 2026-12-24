// codechi:test zut
use crate::ObjectHeadsCut;

#[test]
fn fresh_cut_holds_nothing() {
    for max in [0, 1, u64::MAX] {
        let cut = ObjectHeadsCut::new(max);
        assert_eq!(cut.held(), 0, "max_bytes {max}");
        assert_eq!(cut.finish(), Ok(Vec::<Vec<u8>>::new()), "max_bytes {max}");
    }
}
