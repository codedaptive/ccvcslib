// codechi:test zut
use super::is_private_slot_folder::is_private_slot_folder;

#[test]
fn only_our_own_owner_only_directory_is_private() {
    const US: u32 = 501;
    const OTHER: u32 = 502;
    // (name, folder_is_dir, folder_owner, folder_mode, expected)
    let rows = [
        ("ours, 0o700 directory", true, US, 0o40700, true),
        ("owned by another uid, 0o700", true, OTHER, 0o40700, false),
        ("ours, 0o750", true, US, 0o40750, false),
        ("ours, 0o707", true, US, 0o40707, false),
        ("not a directory (a link)", false, US, 0o120700, false),
    ];
    for (name, folder_is_dir, folder_owner, folder_mode, expected) in rows {
        assert_eq!(is_private_slot_folder(US, folder_is_dir, folder_owner, folder_mode), expected, "{name}");
    }
}
