// codechi:test zut
use crate::is_full_revision_id::is_full_revision_id;

#[test]
fn is_full_revision_id_accepts_only_forty_or_sixty_four_ascii_hex_digits() {
    for length in 0..=70 {
        for digit in ['0', '9', 'a', 'f', 'A', 'F'] {
            let expected = length == 40 || length == 64;
            assert_eq!(is_full_revision_id(&digit.to_string().repeat(length)), expected, "length {length}, digit {digit}");
        }
    }
    for (label, value) in [
        ("non-hex letter at 40", format!("{}g", "a".repeat(39))),
        ("non-hex letter at 64", format!("g{}", "a".repeat(63))),
        ("option at 40", format!("--{}", "a".repeat(38))),
        ("caret at 40", format!("^{}", "a".repeat(39))),
        ("trailing line feed", format!("{}\n", "a".repeat(39))),
        ("space inside", format!("{} {}", "a".repeat(20), "a".repeat(19))),
        ("non-ASCII", format!("é{}", "a".repeat(38))),
    ] {
        assert!(!is_full_revision_id(&value), "{label}: {value:?}");
    }
}
