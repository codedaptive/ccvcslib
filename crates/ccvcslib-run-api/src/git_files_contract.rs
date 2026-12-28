use crate::{GitFiles, GitFilesFixture, PathKind, ScriptedPath};
use std::io::ErrorKind::{NotFound, PermissionDenied};
use std::path::Path;

pub fn git_files_contract(fixture: &impl GitFilesFixture) {
    let folder = fixture.root().join("folder");
    let file = folder.join("a");
    let missing = fixture.root().join("missing");
    let link = fixture.root().join("link");
    let parent_link = fixture.root().join("parent_link");
    let chain = fixture.root().join("chain");
    let refused = fixture.root().join("refused");
    let files = fixture.files(vec![
        (fixture.root().to_owned(), ScriptedPath::Folder(vec![
            folder.clone(), link.clone(), parent_link.clone(), chain.clone(), refused.clone(),
        ])),
        (parent_link.clone(), ScriptedPath::Link(folder.clone())),
        (chain.clone(), ScriptedPath::Link(parent_link.clone())),
        (folder.clone(), ScriptedPath::Folder(vec![folder.join("z"), file.clone()])),
        (file.clone(), ScriptedPath::File(b"a\0\xff\n".to_vec())),
        (folder.join("z"), ScriptedPath::File(vec![])),
        (link.clone(), ScriptedPath::Link(file.clone())),
        (refused.clone(), ScriptedPath::Refused(PermissionDenied)),
    ]);

    assert_eq!(files.read_bytes(&file).map_err(|e| e.kind()), Ok(b"a\0\xff\n".to_vec()), "file bytes");
    assert_eq!(files.read_bytes(&missing).map_err(|e| e.kind()), Err(NotFound), "missing read");
    #[cfg(unix)]
    assert_eq!(files.canonical(&link).map_err(|e| e.kind()), Ok(fixture.cwd().join(&file)), "canonical link target");
    #[cfg(unix)]
    for (name, path, expected) in [
        ("canonical parent link", parent_link.join("a"), Ok(fixture.cwd().join(&file))),
        ("canonical chained parent link", chain.join("a"), Ok(fixture.cwd().join(&file))),
        ("canonical missing under parent link", parent_link.join("missing"), Err(NotFound)),
    ] {
        assert_eq!(files.canonical(&path).map_err(|e| e.kind()), expected, "{name}");
    }
    assert_eq!(files.canonical(&missing).map_err(|e| e.kind()), Err(NotFound), "canonical missing");
    assert!(!files.exists(&missing), "missing exists");
    assert!(files.exists(&file), "file exists");
    let mut entries = files.read_dir(&folder).unwrap_or_else(|e| panic!("folder entries: {e}"));
    entries.sort();
    assert_eq!(entries, [file.clone(), folder.join("z")], "folder entries");

    for (name, path, follow, expected) in [
        ("file", &file, false, Ok(PathKind::File)),
        ("folder", &folder, true, Ok(PathKind::Folder)),
        ("missing", &missing, true, Err(NotFound)),
        #[cfg(unix)]
        ("under a file", &file.join("x"), false, Err(std::io::ErrorKind::NotADirectory)),
        #[cfg(unix)]
        ("link", &link, false, Ok(PathKind::Link)),
        #[cfg(unix)]
        ("link target", &link, true, Ok(PathKind::File)),
    ] {
        assert_eq!(files.kind(path, follow).map_err(|e| e.kind()), expected, "kind: {name}");
    }
    #[cfg(unix)]
    if fixture.can_refuse() {
        assert_eq!(files.read_bytes(&refused).map_err(|e| e.kind()), Err(PermissionDenied), "refused read");
    }
    for home in [Some(Path::new("contract-home")), None] {
        fixture.with_home(home, |files| assert_eq!(files.home().as_deref(), home, "home: {home:?}"));
    }
    crate::git_files_write_rows::git_files_write_rows(fixture, &files);
}
