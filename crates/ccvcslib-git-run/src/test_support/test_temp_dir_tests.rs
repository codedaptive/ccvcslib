// codechi:test zit
use super::TempDir;

#[test]
fn drop_removes_the_folder_and_its_contents() {
    let tmp = TempDir::new("drop-contents");
    let path = tmp.path.clone();
    std::fs::create_dir(tmp.join("nested")).unwrap();
    std::fs::write(tmp.join("nested/file"), b"contents").unwrap();
    drop(tmp);
    assert!(!path.exists());
}
