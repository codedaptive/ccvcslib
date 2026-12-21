// codechi:test zut
use crate::TempIndex;
use ccvcslib_run_api::{GitFilesAsked as Asked, ScriptedGitFiles, ScriptedPath};
use std::path::Path;

#[test]
fn temp_index_uses_a_private_unsplit_index_and_drops_its_folder() {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let folder = root.join("ccvcslib-run-0");
    let path = folder.join("index");
    let files = ScriptedGitFiles::new(vec![(root.into(), ScriptedPath::Folder(vec![]))], None).with_temp_dir(root.into());
    let temp = TempIndex::make(&files).unwrap();
    assert_eq!(temp.path(), path);
    assert_eq!(temp.env(), [
        ("GIT_INDEX_FILE", path.to_str()),
        ("GIT_CONFIG_COUNT", Some("1")),
        ("GIT_CONFIG_KEY_0", Some("core.splitIndex")),
        ("GIT_CONFIG_VALUE_0", Some("false")),
    ]);
    let mut calls = vec![
        Asked::TempDir,
        Asked::FreshName(root.into(), "ccvcslib-run".into()),
        Asked::CreateDir(folder.clone()),
    ];
    assert_eq!(files.asked(), calls);
    drop(temp);
    calls.push(Asked::RemoveDirAll(folder));
    assert_eq!(files.asked(), calls);
}
