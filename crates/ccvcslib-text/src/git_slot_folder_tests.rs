// codechi:test zut
use super::git_slot_folder::git_slot_folder;
use std::path::{Path, PathBuf};

#[test]
fn the_folder_carries_the_uid_when_there_is_one() {
    let rows = [
        ("/tmp", Some(501), "/tmp/ccvcslib-git-slots-501"),
        ("/var/tmp", Some(0), "/var/tmp/ccvcslib-git-slots-0"),
        ("/tmp", None, "/tmp/ccvcslib-git-slots"),
    ];
    for (temp_dir, uid, expected) in rows {
        assert_eq!(git_slot_folder(Path::new(temp_dir), uid), PathBuf::from(expected), "{temp_dir} {uid:?}");
    }
}
