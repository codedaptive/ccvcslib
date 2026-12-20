// codechi:test zut
use crate::index_has_skip_worktree::index_has_skip_worktree;

const SKIP: u16 = 0x4000;
const INTENT_TO_ADD: u16 = 0x2000;

/// One entry: zeroed stat fields, an id of `hash_len` bytes, flags with the name length (and 0x4000 when `extended`
/// is given), the extended word, then the name: in version 4 after `varint` and NUL-terminated, else NUL-padded so
/// the entry is a multiple of 8 bytes long with at least one NUL.
fn entry(version: u32, hash_len: usize, extended: Option<u16>, varint: &[u8], name: &str) -> Vec<u8> {
    let mut bytes = vec![0u8; 40];
    bytes.extend(vec![0xab; hash_len]);
    let flags = name.len() as u16 | if extended.is_some() { 0x4000 } else { 0 };
    bytes.extend(flags.to_be_bytes());
    if let Some(word) = extended {
        bytes.extend(word.to_be_bytes());
    }
    if version == 4 {
        bytes.extend(varint);
    }
    bytes.extend(name.as_bytes());
    bytes.push(0);
    while version != 4 && !bytes.len().is_multiple_of(8) {
        bytes.push(0);
    }
    bytes
}

/// A whole index: header, entries, extensions (signature and body), and a zeroed checksum of `hash_len` bytes.
fn index(version: u32, hash_len: usize, entries: &[Vec<u8>], extensions: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut bytes = b"DIRC".to_vec();
    bytes.extend(version.to_be_bytes());
    bytes.extend((entries.len() as u32).to_be_bytes());
    entries.iter().for_each(|e| bytes.extend(e));
    for (signature, body) in extensions {
        bytes.extend(*signature);
        bytes.extend((body.len() as u32).to_be_bytes());
        bytes.extend(*body);
    }
    bytes.extend(vec![0; hash_len]);
    bytes
}

#[test]
fn index_has_skip_worktree_reads_marks_versions_and_extensions() {
    let plain3 = entry(3, 20, None, &[], "a");
    let marked3 = entry(3, 20, Some(SKIP), &[], "dir/b");
    let marked_then_link = index(3, 20, &[plain3.clone(), marked3.clone()], &[(b"link", &[1; 20])]);
    let mut truncated = index(3, 20, &[plain3.clone(), marked3.clone()], &[]);
    truncated.truncate(12 + plain3.len() + 50);
    let mut no_checksum = index(2, 20, &[entry(2, 20, None, &[], "a")], &[]);
    no_checksum.truncate(no_checksum.len() - 20);
    let rows: Vec<(&str, Vec<u8>, usize, Option<bool>)> = vec![
        ("v2, no marks", index(2, 20, &[entry(2, 20, None, &[], "a"), entry(2, 20, None, &[], "abcdefg")], &[]), 20, Some(false)),
        ("v2 extended entry is broken", index(2, 20, &[entry(2, 20, Some(0), &[], "a")], &[]), 20, None),
        ("v3, later entry marked", index(3, 20, &[plain3.clone(), marked3.clone()], &[]), 20, Some(true)),
        ("v3 extended, not marked", index(3, 20, &[entry(3, 20, Some(INTENT_TO_ADD), &[], "a")], &[]), 20, Some(false)),
        (
            "v4 prefix-compressed, later entry marked",
            index(4, 20, &[entry(4, 20, None, &[0], "dir/a"), entry(4, 20, Some(SKIP), &[0x80, 0x48], "b")], &[]),
            20,
            Some(true),
        ),
        ("v4, no marks", index(4, 20, &[entry(4, 20, None, &[0], "dir/a"), entry(4, 20, None, &[4], "b")], &[]), 20, Some(false)),
        ("other extension, no mark", index(3, 20, std::slice::from_ref(&plain3), &[(b"TREE", b"abc")]), 20, Some(false)),
        ("link extension, no mark", index(3, 20, std::slice::from_ref(&plain3), &[(b"link", &[1; 20])]), 20, None),
        ("link after a mark", marked_then_link, 20, Some(true)),
        ("version 5", index(5, 20, std::slice::from_ref(&plain3), &[]), 20, None),
        ("bad signature", b"DIRX\0\0\0\x02\0\0\0\0".to_vec(), 20, None),
        ("truncated inside an entry", truncated, 20, None),
        ("checksum missing", no_checksum, 20, None),
        ("empty", Vec::new(), 20, None),
        ("sha256 ids, marked", index(3, 32, &[entry(3, 32, None, &[], "a"), entry(3, 32, Some(SKIP), &[], "b")], &[]), 32, Some(true)),
        ("sha256 ids, no marks", index(3, 32, &[entry(3, 32, None, &[], "a")], &[]), 32, Some(false)),
    ];
    for (case, bytes, hash_len, expected) in rows {
        assert_eq!(index_has_skip_worktree(&bytes, hash_len), expected, "{case}");
    }
}
