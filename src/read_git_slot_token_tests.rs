// codechi:test zut
use super::git_slot_token::GitSlotToken;
use super::read_git_slot_token::read_git_slot_token;
use std::path::PathBuf;

#[test]
fn read_git_slot_token_answers_each_inherited_value() {
    // An absolute folder on every platform, as `git_slot_folder_usable` answers one.
    let folder = std::env::temp_dir().join("ccvcslib-git-slots-501");
    let other = std::env::temp_dir().join("elsewhere");
    let in_folder = |name: &str| folder.join(name);
    let rows: [(&str, Option<PathBuf>, Option<&PathBuf>, GitSlotToken); 10] = [
        ("absent", None, Some(&folder), GitSlotToken::Fresh),
        ("absent, no folder", None, None, GitSlotToken::Fresh),
        ("in-process", Some(PathBuf::from("in-process")), Some(&folder), GitSlotToken::InProcess),
        ("in-process, no folder", Some(PathBuf::from("in-process")), None, GitSlotToken::InProcess),
        ("a slot in the folder", Some(in_folder("slot-3")), Some(&folder), GitSlotToken::Nested(in_folder("slot-3-1"))),
        ("a nested slot", Some(in_folder("slot-3-1")), Some(&folder), GitSlotToken::Nested(in_folder("slot-3-1-1"))),
        ("a path outside the folder", Some(other.join("slot-3")), Some(&folder), GitSlotToken::InProcess),
        ("a relative path", Some(PathBuf::from("slot-3")), Some(&folder), GitSlotToken::InProcess),
        ("folder/../x", Some(folder.join("..").join("x")), Some(&folder), GitSlotToken::InProcess),
        ("no usable folder", Some(in_folder("slot-3")), None, GitSlotToken::InProcess),
    ];
    for (name, value, folder, expected) in rows {
        let value = value.as_deref().map(|path| path.as_os_str());
        assert_eq!(read_git_slot_token(value, folder.map(PathBuf::as_path)), expected, "{name}");
    }
}
