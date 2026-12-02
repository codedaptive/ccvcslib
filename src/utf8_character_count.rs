//! `utf8_character_count`: how many characters a run of UTF-8 bytes holds, counted byte by byte.

/// The bytes of `bytes` that are not UTF-8 continuation bytes (`10xxxxxx`): each character of valid UTF-8 has exactly
/// one such byte, its first, so counts over consecutive chunks add up to the count of the whole, wherever a chunk
/// boundary falls inside a character.
pub(crate) fn utf8_character_count(bytes: &[u8]) -> u64 {
    bytes.iter().map(|&byte| u64::from(byte & 0xC0 != 0x80)).sum()
}
