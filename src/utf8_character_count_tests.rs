// codechi:test zut
use super::utf8_character_count::utf8_character_count;

#[test]
fn utf8_character_count_counts_the_bytes_that_start_a_character() {
    for (label, bytes, expected) in [
        ("empty", &b""[..], 0),
        ("ascii", &b"abc\n"[..], 4),
        ("e acute, two bytes", &[0xC3, 0xA9][..], 1),
        ("nihon, three bytes each", &[0xE6, 0x97, 0xA5, 0xE6, 0x9C, 0xAC][..], 2),
        ("grinning face, four bytes", &[0xF0, 0x9F, 0x98, 0x80][..], 1),
        ("mixed: a, e acute, space, nihon", &[0x61, 0xC3, 0xA9, 0x20, 0xE6, 0x97, 0xA5, 0xE6, 0x9C, 0xAC][..], 5),
    ] {
        assert_eq!(utf8_character_count(bytes), expected, "{label}");
    }
}

#[test]
fn utf8_character_count_over_chunks_split_inside_a_character_adds_up_to_the_whole() {
    // "a日😀": 1 + 3 + 4 bytes, three characters; every split point, including inside both multi-byte characters.
    let whole = [0x61, 0xE6, 0x97, 0xA5, 0xF0, 0x9F, 0x98, 0x80];
    for split in 0..=whole.len() {
        let (head, tail) = whole.split_at(split);
        assert_eq!(utf8_character_count(head) + utf8_character_count(tail), 3, "split at {split}");
    }
}
