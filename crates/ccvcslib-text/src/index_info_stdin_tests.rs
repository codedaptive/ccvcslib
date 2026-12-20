// codechi:test zut
//! Unit tests of `index_info_stdin`: the exact bytes `update-index -z --index-info` is fed.

use super::index_info_stdin::index_info_stdin;
use ccvcslib_data::{Revision, RevisionEntryKind, TreeEntry};

#[test]
fn index_info_stdin_writes_set_and_remove_lines() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    let entry = |kind| TreeEntry { id: Revision(id.into()), kind };
    let (file, executable) = (entry(RevisionEntryKind::File), entry(RevisionEntryKind::ExecutableFile));
    let (link, nested) = (entry(RevisionEntryKind::Link), entry(RevisionEntryKind::NestedRepository));
    for (entries, id_len, expected) in [
        (vec![("f", Some(&file))], 40, &b"100644 0123456789abcdef0123456789abcdef01234567\tf\0"[..]),
        (vec![("bin/x", Some(&executable))], 40, b"100755 0123456789abcdef0123456789abcdef01234567\tbin/x\0"),
        (vec![("l", Some(&link))], 40, b"120000 0123456789abcdef0123456789abcdef01234567\tl\0"),
        (vec![("sub", Some(&nested))], 40, b"160000 0123456789abcdef0123456789abcdef01234567\tsub\0"),
        (vec![("gone", None)], 40, b"0 0000000000000000000000000000000000000000\tgone\0"),
        (vec![("gone", None)], 64, b"0 0000000000000000000000000000000000000000000000000000000000000000\tgone\0"),
        (
            vec![("a*", Some(&file)), ("a:b", None)],
            40,
            b"100644 0123456789abcdef0123456789abcdef01234567\ta*\x000 0000000000000000000000000000000000000000\ta:b\0",
        ),
    ] {
        assert_eq!(index_info_stdin(&entries, id_len), expected, "{entries:?} {id_len}");
    }
}
