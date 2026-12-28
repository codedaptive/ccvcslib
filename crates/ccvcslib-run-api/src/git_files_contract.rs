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
    let deep = fixture.root().join("deep");
    let refused = fixture.root().join("refused");
    let files = fixture.files(vec![
        (fixture.root().to_owned(), ScriptedPath::Folder(vec![
            folder.clone(), link.clone(), parent_link.clone(), chain.clone(), deep.clone(), refused.clone(),
        ])),
        (parent_link.clone(), ScriptedPath::Link(folder.clone())),
        (chain.clone(), ScriptedPath::Link(parent_link.clone())),
        (deep.clone(), ScriptedPath::Link(folder.join("sub"))),
        (folder.clone(), ScriptedPath::Folder(vec![folder.join("z"), file.clone(), folder.join("sub")])),
        (folder.join("sub"), ScriptedPath::Folder(vec![folder.join("sub/b")])),
        (folder.join("sub/b"), ScriptedPath::File(b"b".to_vec())),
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
    assert_eq!(entries, [file.clone(), folder.join("sub"), folder.join("z")], "folder entries");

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
    {
        for (name, path, follow, expected) in [
            ("parent link file", parent_link.join("a"), false, Ok(PathKind::File)),
            ("chained parent file", chain.join("a"), true, Ok(PathKind::File)),
            ("parent link folder", parent_link.join("sub"), false, Ok(PathKind::Folder)),
        ] {
            assert_eq!(files.kind(&path, follow).map_err(|e| e.kind()), expected, "kind: {name}");
        }
        for (name, path, expected) in [
            ("parent link file", parent_link.join("a"), Ok(b"a\0\xff\n".to_vec())),
            ("chained parent file", chain.join("sub/b"), Ok(b"b".to_vec())),
            ("resolved parent traversal", deep.join("../a"), Ok(b"a\0\xff\n".to_vec())),
            ("file before parent traversal", folder.join("a/../z"), Err(std::io::ErrorKind::NotADirectory)),
            ("missing before parent traversal", missing.join("../folder/a"), Err(NotFound)),
        ] {
            assert_eq!(files.read_bytes(&path).map_err(|e| e.kind()), expected, "read_bytes: {name}");
        }
        assert_eq!(files.read_dir(&parent_link.join("sub")).map_err(|e| e.kind()),
            Ok(vec![parent_link.join("sub/b")]), "read_dir: parent link folder");
        for (name, path, expected) in [
            ("parent link file", parent_link.join("a"), true),
            ("parent link missing", parent_link.join("missing"), false),
        ] {
            assert_eq!(files.exists(&path), expected, "exists: {name}");
        }
        assert_eq!(files.write(&parent_link.join("w"), b"w").map_err(|e| e.kind()), Ok(()), "write through parent link");
        assert_eq!(files.read_bytes(&folder.join("w")).map_err(|e| e.kind()), Ok(b"w".to_vec()), "write target bytes");
        let mut entries = files.read_dir(&folder).unwrap();
        entries.sort();
        assert_eq!(entries, [file.clone(), folder.join("sub"), folder.join("w"), folder.join("z")], "write target listing");
        assert_eq!(files.rename(&parent_link.join("w"), &deep.join("w2")).map_err(|e| e.kind()), Ok(()), "rename through parent links");
        assert_eq!(files.read_bytes(&folder.join("sub/w2")).map_err(|e| e.kind()), Ok(b"w".to_vec()), "rename target bytes");
        assert!(!files.exists(&folder.join("w")), "rename source gone");
        let mut entries = files.read_dir(&folder.join("sub")).unwrap();
        entries.sort();
        assert_eq!(entries, [folder.join("sub/b"), folder.join("sub/w2")], "rename target listing");
        assert_eq!(files.remove_file(&parent_link.join("sub/w2")).map_err(|e| e.kind()), Ok(()), "remove file through parent link");
        assert!(!files.exists(&folder.join("sub/w2")), "removed file gone");
        assert_eq!(files.read_dir(&folder.join("sub")).map_err(|e| e.kind()), Ok(vec![folder.join("sub/b")]), "removed file listing");
        assert_eq!(files.create_dir(&parent_link.join("made_here")).map_err(|e| e.kind()), Ok(()), "create dir through parent link");
        assert_eq!(files.kind(&folder.join("made_here"), false).map_err(|e| e.kind()), Ok(PathKind::Folder), "created dir kind");
        let mut entries = files.read_dir(&folder).unwrap();
        entries.sort();
        assert_eq!(entries, [file.clone(), folder.join("made_here"), folder.join("sub"), folder.join("z")], "created dir listing");
        assert_eq!(files.remove_dir_all(&parent_link.join("made_here")).map_err(|e| e.kind()), Ok(()), "remove dir through parent link");
        assert!(!files.exists(&folder.join("made_here")), "removed dir gone");
        let mut many = fixture.root().to_path_buf();
        for _ in 0..16 {
            many.push("parent_link");
            many.push("..");
        }
        many.push("folder");
        many.push("a");
        assert_eq!(files.read_bytes(&many).map_err(|e| e.kind()), Ok(b"a\0\xff\n".to_vec()), "read_bytes: one link expanded many times");
        assert_eq!(files.copy(&missing, &file.join("..").join("x")).map_err(|e| e.kind()), Err(NotFound), "copy: missing source before a bad destination");
        assert_eq!(files.create_dir(&folder.join("linked-0")).map_err(|e| e.kind()), Ok(()));
        let name = files.fresh_name(&parent_link, "linked");
        assert_eq!(name.parent(), Some(parent_link.as_path()), "fresh_name: parent link folder");
        assert!(!files.exists(&name), "fresh_name: not taken behind a parent link");
        assert_eq!(files.remove_dir_all(&folder.join("linked-0")).map_err(|e| e.kind()), Ok(()));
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
