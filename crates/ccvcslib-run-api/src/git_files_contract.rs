use crate::{GitFiles, GitFilesFixture, PathKind, ScriptedPath};
use std::{io::ErrorKind::{NotFound, PermissionDenied}, path::Path};
pub fn git_files_contract(fixture: &impl GitFilesFixture) {
    let [folder, missing, link, parent_link] = ["folder", "missing", "link", "parent_link"].map(|name| fixture.root().join(name));
    let [chain, deep, refused, denied] = ["chain", "deep", "refused", "denied"].map(|name| fixture.root().join(name));
    let file = folder.join("a");
    #[cfg(unix)]
    let relative_file = std::iter::repeat_n("..", fixture.cwd().components().skip(1).count().max(1))
        .collect::<std::path::PathBuf>().join(file.strip_prefix("/").unwrap());
    let files = fixture.files(vec![
        (fixture.root().to_owned(), ScriptedPath::Folder(vec![folder.clone(), link.clone(), parent_link.clone(), chain.clone(), deep.clone(), refused.clone()])),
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
        (denied.clone(), ScriptedPath::Unreachable(PermissionDenied)),
        (fixture.root().join("nest/inner/relative"), ScriptedPath::Link("../../folder/a".into())),
        (fixture.root().join("implicit/deep/leaf"), ScriptedPath::File(b"implicit".to_vec())),
        (fixture.root().join("implicit/deep/second"), ScriptedPath::File(vec![])),
        (fixture.root().join("implicit/direct"), ScriptedPath::File(vec![])),
        #[cfg(unix)]
        (relative_file.clone(), ScriptedPath::File(b"a\0\xff\n".to_vec())),
        (fixture.root().join("cycle-a"), ScriptedPath::Link("cycle-b".into())),
        (fixture.root().join("cycle-b"), ScriptedPath::Link("cycle-a".into())),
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
    ] { assert_eq!(files.canonical(&path).map_err(|e| e.kind()), expected, "{name}"); }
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
    let implicit = files.canonical(fixture.root()).unwrap().join("implicit");
    for path in [fixture.root().join("implicit"), fixture.root().join("implicit/deep/..")] {
        for follow in [false, true] { assert_eq!(files.kind(&path, follow).map_err(|e| e.kind()), Ok(PathKind::Folder), "implicit kind: {path:?}"); }
        assert!(files.exists(&path), "implicit exists: {path:?}");
        assert_eq!(files.canonical(&path).map_err(|e| e.kind()), Ok(implicit.clone()), "implicit canonical: {path:?}");
        let mut entries = files.read_dir(&path).unwrap_or_else(|e| panic!("implicit entries: {path:?}: {e}"));
        entries.sort();
        assert_eq!(entries, [path.join("deep"), path.join("direct")], "implicit entries: {path:?}");
    }
    #[cfg(unix)]
    {
        for (name, path, follow, expected) in [
            ("parent link file", parent_link.join("a"), false, Ok(PathKind::File)),
            ("chained parent file", chain.join("a"), true, Ok(PathKind::File)),
            ("parent link folder", parent_link.join("sub"), false, Ok(PathKind::Folder)),
            ("folder link with slash", fixture.root().join("parent_link/"), false, Ok(PathKind::Folder)),
            ("file link with slash", fixture.root().join("link/"), false, Err(std::io::ErrorKind::NotADirectory)),
            ("refused file parent", refused.join("child"), false, Err(std::io::ErrorKind::NotADirectory)),
            ("missing intermediate", missing.join("child"), false, Err(NotFound)),
        ] {
            assert_eq!(files.kind(&path, follow).map_err(|e| e.kind()), expected, "kind: {name}");
        }
        for (name, path, expected) in [
            ("parent link file", parent_link.join("a"), Ok(b"a\0\xff\n".to_vec())),
            ("chained parent file", chain.join("sub/b"), Ok(b"b".to_vec())),
            ("resolved parent traversal", deep.join("../a"), Ok(b"a\0\xff\n".to_vec())),
            ("file before parent traversal", folder.join("a/../z"), Err(std::io::ErrorKind::NotADirectory)),
            ("missing before parent traversal", missing.join("../folder/a"), Err(NotFound)),
            ("nested relative link target", fixture.root().join("nest/inner/relative"), Ok(b"a\0\xff\n".to_vec())),
            ("implicit parents before dotdot", fixture.root().join("implicit/deep/../deep/leaf"), Ok(b"implicit".to_vec())),
            ("implicit parents down", fixture.root().join("implicit/deep/leaf"), Ok(b"implicit".to_vec())),
            ("leading dotdot", relative_file, Ok(b"a\0\xff\n".to_vec())),
            ("absolute root dotdot", Path::new("/..").join(file.strip_prefix("/").unwrap()), Ok(b"a\0\xff\n".to_vec())),
            ("refused before dotdot", refused.join("../folder/a"), Err(std::io::ErrorKind::NotADirectory)),
        ] {
            assert_eq!(files.read_bytes(&path).map_err(|e| e.kind()), expected, "read_bytes: {name}");
        }
        fixture.assert_cycle(&files.read_bytes(&fixture.root().join("cycle-a")).unwrap_err());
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
        let many = fixture.root().join("parent_link/../".repeat(16)).join("folder/a");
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
        for path in [denied.join("child"), denied.join("../folder/a")] {
            assert_eq!(files.read_bytes(&path).map_err(|e| e.kind()), Err(PermissionDenied), "denied traversal: {path:?}");
        }
    }
    for home in [Some(Path::new("contract-home")), None] {
        fixture.with_home(home, |files| assert_eq!(files.home().as_deref(), home, "home: {home:?}"));
    }
    crate::git_files_write_rows::git_files_write_rows(fixture, &files);
}
