// codechi:test zut
use super::PrivateIndex;
use ccvcslib_run_api::{GitFiles, GitFilesAsked::*, ScriptedGitFiles, ScriptedPath};
use std::path::Path;

#[test]
fn beside_skips_a_used_suffixed_name() {
    let folder = Path::new("copy/.git");
    let first = folder.join("ccvcslib-fill-0.index");
    let second = folder.join("ccvcslib-fill-1.index");
    let files = ScriptedGitFiles::new(vec![(first.clone(), ScriptedPath::Link("absent".into()))], None);
    let private = PrivateIndex::beside(&files, &folder.join("index"));
    assert_eq!(private.path, second);
    assert_eq!(files.asked(), [
        FreshName(folder.into(), "ccvcslib-fill".into()), Kind(first, false),
        FreshName(folder.into(), "ccvcslib-fill".into()), Kind(second, false),
    ]);
}

#[test]
fn drop_removes_private_index_and_lock() {
    let folder = Path::new("repo");
    let path = folder.join("ccvcslib-fill-0.index");
    let lock = folder.join("ccvcslib-fill-0.index.lock");
    let files = ScriptedGitFiles::new(vec![(folder.into(), ScriptedPath::Folder(vec![]))], None);
    let private = PrivateIndex::beside(&files, &folder.join("index"));
    files.create_new(&path).unwrap();
    files.create_new(&lock).unwrap();
    drop(private);
    assert_eq!(files.asked(), [
        FreshName(folder.into(), "ccvcslib-fill".into()), Kind(path.clone(), false),
        CreateNew(path.clone()), CreateNew(lock.clone()), RemoveFile(path.clone()), RemoveFile(lock.clone()),
    ]);
    assert!(!files.exists(&path) && !files.exists(&lock));
}
