// codechi:test zut
use crate::RunFolder;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::{GitFilesAsked as Asked, ScriptedGitFiles, ScriptedPath};
use std::path::Path;

#[test]
fn run_folder_creates_and_removes_a_fresh_directory() {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let folder = root.join("ccvcslib-run-0");
    for (paths, expected) in [
        (vec![(root.into(), ScriptedPath::Folder(vec![]))], Ok(folder.clone())),
        (vec![], Err(VcsError::Failed("cannot make a temporary folder: entity not found".into()))),
    ] {
        let files = ScriptedGitFiles::new(paths, None).with_temp_dir(root.into());
        let mut calls = vec![Asked::TempDir, Asked::FreshName(root.into(), "ccvcslib-run".into()), Asked::CreateDir(folder.clone())];
        let result = RunFolder::make(&files);
        assert_eq!(files.asked(), calls);
        if expected.is_ok() {
            calls.push(Asked::RemoveDirAll(folder.clone()));
        }
        assert_eq!(result.map(|dir| dir.path().to_owned()), expected);
        assert_eq!(files.asked(), calls);
    }
}
