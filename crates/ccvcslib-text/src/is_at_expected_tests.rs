// codechi:test zut
use super::is_at_expected::is_at_expected;
use ccvcslib_data::{Expected, Revision};

#[test]
fn is_at_expected_compares_the_read_back_ref() {
    let lower = Revision("abcdef0123456789abcdef0123456789abcdef01".into());
    let upper = Revision("ABCDEF0123456789ABCDEF0123456789ABCDEF01".into());
    let other = Revision("1111111111111111111111111111111111111111".into());
    for (expected, current, holds) in [
        (Expected::MustNotExist, None, true),
        (Expected::MustNotExist, Some(&lower), false),
        (Expected::At(lower.clone()), Some(&lower), true),
        (Expected::At(upper.clone()), Some(&lower), true),
        (Expected::At(lower.clone()), Some(&other), false),
        (Expected::At(lower.clone()), None, false),
    ] {
        assert_eq!(is_at_expected(&expected, current), holds, "{expected:?} vs {current:?}");
    }
}
