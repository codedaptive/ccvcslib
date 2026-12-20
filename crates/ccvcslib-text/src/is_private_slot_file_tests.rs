// codechi:test zut
use super::is_private_slot_file::is_private_slot_file;

#[test]
fn only_our_own_owner_only_regular_file_with_one_link_is_private() {
    const US: u32 = 501;
    const OTHER: u32 = 502;
    // (name, is_file, owner, mode, nlink, expected)
    let rows = [
        ("ours, regular 0600, one link", true, US, 0o100600, 1, true),
        ("owned by another uid", true, OTHER, 0o100600, 1, false),
        ("ours, 0640", true, US, 0o100640, 1, false),
        ("ours, 0606", true, US, 0o100606, 1, false),
        ("ours, two links", true, US, 0o100600, 2, false),
        ("not a regular file (a FIFO)", false, US, 0o010600, 1, false),
    ];
    for (name, is_file, owner, mode, nlink, expected) in rows {
        assert_eq!(is_private_slot_file(US, is_file, owner, mode, nlink), expected, "{name}");
    }
}
