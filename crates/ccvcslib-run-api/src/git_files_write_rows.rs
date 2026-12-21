use crate::{GitFiles, GitFilesFixture, PathKind};
use std::io::ErrorKind::{AlreadyExists, InvalidInput, NotFound};
use std::path::Path;

pub(crate) fn git_files_write_rows(fixture: &impl GitFilesFixture, files: &impl GitFiles) {
    let root = fixture.root();
    let new = root.join("new");
    let missing = root.join("missing");
    let copied = root.join("copied");
    let moved = root.join("moved");
    let lock = root.join("lock");
    let made = root.join("made");
    let inner = made.join("inner");

    assert_eq!(files.write(&new, b"w\0\xff\n").map_err(|e| e.kind()), Ok(()), "write");
    assert_eq!(files.read_bytes(&new).map_err(|e| e.kind()), Ok(b"w\0\xff\n".to_vec()), "write bytes");
    assert_eq!(files.write(&root.join("absent").join("new"), b"x").map_err(|e| e.kind()), Err(NotFound), "write missing parent");

    assert_eq!(files.copy(&root.join("folder").join("a"), &copied).map_err(|e| e.kind()), Ok(4), "copy count");
    assert_eq!(files.read_bytes(&copied).map_err(|e| e.kind()), Ok(b"a\0\xff\n".to_vec()), "copy bytes");
    assert_eq!(files.copy(&missing, &copied).map_err(|e| e.kind()), Err(NotFound), "copy missing");

    assert_eq!(files.rename(&copied, &moved).map_err(|e| e.kind()), Ok(()), "rename");
    assert_eq!(files.read_bytes(&moved).map_err(|e| e.kind()), Ok(b"a\0\xff\n".to_vec()), "rename bytes");
    assert!(!files.exists(&copied), "rename source");
    assert_eq!(files.rename(&missing, &moved).map_err(|e| e.kind()), Err(NotFound), "rename missing");

    assert_eq!(files.create_new(&lock).map_err(|e| e.kind()), Ok(()), "create_new");
    assert_eq!(files.read_bytes(&lock).map_err(|e| e.kind()), Ok(vec![]), "create_new empty");
    assert_eq!(files.create_new(&lock).map_err(|e| e.kind()), Err(AlreadyExists), "create_new existing");

    assert_eq!(files.remove_file(&lock).map_err(|e| e.kind()), Ok(()), "remove_file");
    assert!(!files.exists(&lock), "remove_file gone");
    assert_eq!(files.remove_file(&lock).map_err(|e| e.kind()), Err(NotFound), "remove_file missing");

    assert_eq!(files.create_dir(&made).map_err(|e| e.kind()), Ok(()), "create_dir");
    assert_eq!(files.kind(&made, true).map_err(|e| e.kind()), Ok(PathKind::Folder), "create_dir kind");
    assert_eq!(files.create_dir(&made).map_err(|e| e.kind()), Err(AlreadyExists), "create_dir existing");

    assert_eq!(files.write(&inner, b"x").map_err(|e| e.kind()), Ok(()), "remove_dir_all setup");
    assert_eq!(files.remove_dir_all(&made).map_err(|e| e.kind()), Ok(()), "remove_dir_all");
    assert!(!files.exists(&made), "remove_dir_all folder gone");
    assert!(!files.exists(&inner), "remove_dir_all child gone");
    assert_eq!(files.remove_dir_all(&made).map_err(|e| e.kind()), Err(NotFound), "remove_dir_all missing");

    let first = files.fresh_name(root, "fresh");
    assert_eq!(first.parent(), Some(root));
    assert!(first.file_name().is_some_and(|name| name.to_string_lossy().starts_with("fresh-")));
    assert!(!files.exists(&first));
    assert_eq!(files.create_dir(&first).map_err(|e| e.kind()), Ok(()));
    let second = files.fresh_name(root, "fresh");
    assert_ne!(second, first);
    assert!(!files.exists(&second));
    assert_eq!(second.parent(), Some(root));
    assert!(second.file_name().is_some_and(|name| name.to_string_lossy().starts_with("fresh-")));

    assert_eq!(files.temp_dir(), fixture.temp_dir(), "temp_dir");
    assert_eq!(files.absolute(&Path::new("rel").join("x")).map_err(|e| e.kind()), Ok(fixture.cwd().join("rel").join("x")), "absolute relative");
    assert_eq!(files.absolute(Path::new("")).map_err(|e| e.kind()), Err(InvalidInput), "absolute empty");
}
