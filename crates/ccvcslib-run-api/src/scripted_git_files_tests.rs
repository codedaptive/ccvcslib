// codechi:test zut
use crate::{GitFiles, GitFilesAsked, PathKind, ScriptedGitFiles, ScriptedPath};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[test]
fn fresh_name_advances_without_creating_files() {
    let files = ScriptedGitFiles::new(vec![], None);
    let dir = Path::new("root");
    for expected in ["fill-0", "fill-1"] {
        assert_eq!(files.fresh_name(dir, "fill"), dir.join(expected));
    }
    let call = GitFilesAsked::FreshName(dir.into(), "fill".into());
    assert_eq!(files.asked(), [call.clone(), call]);
}

#[test]
fn asked_records_only_requested_paths_in_order() {
    let files = ScriptedGitFiles::new(
        vec![
            ("a".into(), ScriptedPath::File(vec![])),
            ("dir".into(), ScriptedPath::Folder(vec![])),
            ("alias".into(), ScriptedPath::Link("a".into())),
        ],
        None,
    );
    files.read_bytes(Path::new("a")).unwrap();
    files.read_dir(Path::new("dir")).unwrap();
    files.kind(Path::new("alias"), true).unwrap();
    assert!(files.exists(Path::new("a")));
    assert!(!files.exists(Path::new("missing")));
    assert_eq!(files.home(), None);
    use GitFilesAsked::*;
    assert_eq!(files.asked(), vec![
        ReadBytes("a".into()), ReadDir("dir".into()), Kind("alias".into(), true),
        Exists("a".into()), Exists("missing".into()), Home,
    ]);
}

#[test]
fn scripted_tree_updates_and_records_operations() {
    use GitFilesAsked::*;
    for row in ["write listed", "refused", "rename folder"] {
        let root = PathBuf::from("root");
        let folder = root.join("folder");
        let child = folder.join("child");
        let refused = root.join("refused");
        let files = ScriptedGitFiles::new(vec![
            (root.clone(), ScriptedPath::Folder(vec![folder.clone(), refused.clone()])),
            (folder.clone(), ScriptedPath::Folder(vec![child.clone()])),
            (child.clone(), ScriptedPath::File(b"old".to_vec())),
            (refused.clone(), ScriptedPath::Refused(ErrorKind::PermissionDenied)),
        ], None);
        match row {
            "write listed" => {
                let new = folder.join("new");
                files.write(&new, b"value").unwrap();
                let mut entries = files.read_dir(&folder).unwrap();
                entries.sort();
                assert_eq!(entries, vec![child, new.clone()], "{row}");
                assert_eq!(files.asked(), vec![Write(new, b"value".to_vec()), ReadDir(folder)], "{row}");
            }
            "refused" => {
                assert_eq!(files.write(&refused, b"x").unwrap_err().kind(), ErrorKind::PermissionDenied, "{row}");
                assert_eq!(files.remove_file(&refused).unwrap_err().kind(), ErrorKind::PermissionDenied, "{row}");
                assert_eq!(files.asked(), vec![Write(refused.clone(), b"x".to_vec()), RemoveFile(refused)], "{row}");
            }
            "rename folder" => {
                let moved = root.join("moved");
                let moved_child = moved.join("child");
                files.rename(&folder, &moved).unwrap();
                assert_eq!(files.read_bytes(&moved_child).unwrap(), b"old", "{row}");
                assert!(!files.exists(&child), "{row}");
                assert_eq!(files.asked(), vec![Rename(folder, moved), ReadBytes(moved_child), Exists(child)], "{row}");
            }
            _ => unreachable!(),
        }
    }
}

macro_rules! rename_file_onto_folder {
    ($($name:ident: $explicit:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            use GitFilesAsked::*;
            let source_parent = Path::new("source");
            let dest_parent = Path::new("destination");
            let source = source_parent.join("file");
            let dest = dest_parent.join("folder");
            let child = dest.join("child");
            let mut entries = vec![
                (source_parent.into(), ScriptedPath::Folder(vec![source.clone()])),
                (dest_parent.into(), ScriptedPath::Folder(if $explicit { vec![dest.clone()] } else { vec![] })),
                (source.clone(), ScriptedPath::File(b"source".to_vec())),
                (child.clone(), ScriptedPath::File(b"child".to_vec())),
            ];
            if $explicit {
                entries.push((dest.clone(), ScriptedPath::Folder(vec![child.clone()])));
            }
            let files = ScriptedGitFiles::new(entries, None);
            assert_eq!(files.write(&dest, b"x").map_err(|e| e.kind()), Err(ErrorKind::Other));
            assert_eq!(files.rename(&source, &dest).map_err(|e| e.kind()), Err(ErrorKind::Other));
            assert_eq!(files.read_bytes(&source).unwrap(), b"source");
            assert_eq!(files.read_bytes(&child).unwrap(), b"child");
            assert_eq!(files.read_dir(source_parent).unwrap(), vec![source.clone()]);
            assert_eq!(files.read_dir(dest_parent).unwrap(), if $explicit { vec![dest.clone()] } else { vec![] });
            assert_eq!(files.read_dir(&dest).unwrap(), vec![child.clone()]);
            assert_eq!(files.asked(), [
                Write(dest.clone(), b"x".to_vec()), Rename(source.clone(), dest.clone()),
                ReadBytes(source), ReadBytes(child), ReadDir(source_parent.into()),
                ReadDir(dest_parent.into()), ReadDir(dest),
            ]);
        }
    )+};
}

rename_file_onto_folder! {
    rename_file_onto_implicit_folder: false,
    rename_file_onto_explicit_folder: true,
}

#[test]
fn rename_folder_to_same_path_preserves_its_contents() {
    use GitFilesAsked::*;
    let folder = Path::new("folder");
    let child = folder.join("child");
    let files = ScriptedGitFiles::new(vec![
        (folder.into(), ScriptedPath::Folder(vec![child.clone()])),
        (child.clone(), ScriptedPath::File(b"child".to_vec())),
    ], None);
    assert_eq!(files.rename(folder, folder).map_err(|e| e.kind()), Ok(()));
    assert_eq!(files.read_dir(folder).unwrap(), vec![child.clone()]);
    assert_eq!(files.read_bytes(&child).unwrap(), b"child");
    assert_eq!(files.asked(), [Rename(folder.into(), folder.into()), ReadDir(folder.into()), ReadBytes(child)]);
}

#[test]
fn rename_file_to_same_path_preserves_its_contents() {
    use GitFilesAsked::*;
    let folder = Path::new("folder");
    let file = folder.join("file");
    let files = ScriptedGitFiles::new(vec![
        (folder.into(), ScriptedPath::Folder(vec![file.clone()])),
        (file.clone(), ScriptedPath::File(b"file".to_vec())),
    ], None);
    assert_eq!(files.rename(&file, &file).map_err(|e| e.kind()), Ok(()));
    assert_eq!(files.read_bytes(&file).unwrap(), b"file");
    assert_eq!(files.read_dir(folder).unwrap(), vec![file.clone()]);
    assert_eq!(files.asked(), [Rename(file.clone(), file.clone()), ReadBytes(file), ReadDir(folder.into())]);
}

#[test]
fn implicit_folders_reject_file_removal_and_move_or_remove_their_descendants() {
    use GitFilesAsked::*;
    let source = Path::new("implicit");
    let moved = Path::new("root/moved");
    let files = ScriptedGitFiles::new(vec![
        ("root".into(), ScriptedPath::Folder(vec![])),
        (source.join("direct"), ScriptedPath::File(b"a".to_vec())),
        (source.join("deep/leaf"), ScriptedPath::File(b"b".to_vec())),
    ], None);

    assert_ne!(files.remove_file(source).unwrap_err().kind(), ErrorKind::NotFound);
    files.rename(source, moved).unwrap();
    for (name, bytes) in [("direct", b"a"), ("deep/leaf", b"b")] {
        assert!(!files.exists(&source.join(name)));
        assert_eq!(files.read_bytes(&moved.join(name)).unwrap(), bytes);
    }
    files.remove_dir_all(moved).unwrap();
    assert!(!files.exists(&moved.join("direct")));
    assert!(!files.exists(&moved.join("deep/leaf")));
    assert_eq!(files.asked(), [
        RemoveFile(source.into()), Rename(source.into(), moved.into()),
        Exists(source.join("direct")), ReadBytes(moved.join("direct")),
        Exists(source.join("deep/leaf")), ReadBytes(moved.join("deep/leaf")),
        RemoveDirAll(moved.into()), Exists(moved.join("direct")), Exists(moved.join("deep/leaf")),
    ]);
}

#[test]
fn implicit_parent_lists_new_children_once_and_keeps_descendants() {
    use GitFilesAsked::*;
    let dir = Path::new("implicit");
    let files = ScriptedGitFiles::new(vec![
        (dir.join("deep/a"), ScriptedPath::File(b"a".to_vec())),
        (dir.join("deep/b"), ScriptedPath::File(b"b".to_vec())),
        (dir.join("old"), ScriptedPath::File(b"old".to_vec())),
        ("alias".into(), ScriptedPath::Link(dir.into())),
    ], None);
    let new = Path::new("alias/new");
    files.write(new, b"first").unwrap();
    files.write(new, b"last").unwrap();
    files.create_new(&dir.join("lock")).unwrap();
    files.create_dir(&dir.join("sub")).unwrap();
    let mut entries = files.read_dir(dir).unwrap();
    entries.sort();
    assert_eq!(entries, ["deep", "lock", "new", "old", "sub"].map(|name| dir.join(name)));
    assert_eq!(files.read_bytes(&dir.join("new")).unwrap(), b"last");
    assert_eq!(files.read_bytes(&dir.join("old")).unwrap(), b"old");
    assert_eq!(files.read_bytes(&dir.join("deep/a")).unwrap(), b"a");
    assert_eq!(files.read_bytes(&dir.join("deep/b")).unwrap(), b"b");
    assert_eq!(files.asked(), [
        Write(new.into(), b"first".to_vec()), Write(new.into(), b"last".to_vec()),
        CreateNew(dir.join("lock")), CreateDir(dir.join("sub")), ReadDir(dir.into()),
        ReadBytes(dir.join("new")), ReadBytes(dir.join("old")),
        ReadBytes(dir.join("deep/a")), ReadBytes(dir.join("deep/b")),
    ]);
}

#[test]
fn creation_requires_a_reachable_parent_folder() {
    use ErrorKind::{NotADirectory, NotFound, PermissionDenied};
    let files = ScriptedGitFiles::new(vec![
        ("file".into(), ScriptedPath::File(vec![])),
        ("refused".into(), ScriptedPath::Refused(PermissionDenied)),
        ("blocked".into(), ScriptedPath::Unreachable(PermissionDenied)),
    ], None);
    for (parent, error) in [
        ("absent", NotFound), ("file", NotADirectory),
        ("refused", NotADirectory), ("blocked", PermissionDenied),
    ] {
        let path = Path::new(parent).join("new");
        assert_eq!(files.create_new(&path).unwrap_err().kind(), error, "{parent}");
        assert_eq!(files.write(&path, b"x").unwrap_err().kind(), error, "{parent}");
    }
}

#[test]
fn implicit_folder_rejects_replacement_without_losing_children() {
    use GitFilesAsked::*;
    let dir = Path::new("implicit");
    let alias = Path::new("alias");
    let child = dir.join("child");
    let files = ScriptedGitFiles::new(vec![
        (child.clone(), ScriptedPath::File(b"kept".to_vec())),
        (alias.into(), ScriptedPath::Link(dir.into())),
        ("explicit".into(), ScriptedPath::Folder(vec![])),
    ], None);
    let folder_error = files.write(Path::new("explicit"), b"x").unwrap_err().kind();
    for dest in [dir, alias] {
        assert_eq!(files.write(dest, b"x").unwrap_err().kind(), folder_error, "{dest:?}");
    }
    assert_eq!(files.create_new(dir).unwrap_err().kind(), ErrorKind::AlreadyExists);
    assert_eq!(files.create_dir(dir).unwrap_err().kind(), ErrorKind::AlreadyExists);
    assert_eq!(files.read_dir(dir).unwrap(), std::slice::from_ref(&child));
    assert_eq!(files.read_bytes(&child).unwrap(), b"kept");
    assert_eq!(files.asked(), [
        Write("explicit".into(), b"x".to_vec()), Write(dir.into(), b"x".to_vec()),
        Write(alias.into(), b"x".to_vec()), CreateNew(dir.into()), CreateDir(dir.into()),
        ReadDir(dir.into()), ReadBytes(child),
    ]);
}

#[test]
fn fresh_name_skips_implicit_folders_and_links_under_a_linked_parent() {
    let dir = Path::new("alias");
    let files = ScriptedGitFiles::new(vec![
        (dir.into(), ScriptedPath::Link("target".into())),
        ("target/fill-0/child".into(), ScriptedPath::File(vec![])),
        ("target/fill-1".into(), ScriptedPath::Link("missing".into())),
    ], None);
    assert_eq!(files.fresh_name(dir, "fill"), dir.join("fill-2"));
    assert_eq!(files.asked(), [GitFilesAsked::FreshName(dir.into(), "fill".into())]);
    assert!(!files.exists(&dir.join("fill-2")));
}

#[test]
fn kind_distinguishes_links_targets_and_refused_files() {
    use PathKind::{File, Link};
    let files = ScriptedGitFiles::new(
        vec![
            ("private".into(), ScriptedPath::Refused(ErrorKind::PermissionDenied)),
            ("alias".into(), ScriptedPath::Link("private".into())),
            ("broken".into(), ScriptedPath::Link("absent".into())),
            ("device".into(), ScriptedPath::Other),
            ("device-link".into(), ScriptedPath::Link("device".into())),
            ("blocked".into(), ScriptedPath::Unreachable(ErrorKind::PermissionDenied)),
        ],
        None,
    );
    for (path, follow, expected) in [
        ("private", false, Ok(File)),
        ("alias", false, Ok(Link)),
        ("alias", true, Ok(File)),
        ("broken", false, Ok(Link)),
        ("broken", true, Err(ErrorKind::NotFound)),
        ("absent", false, Err(ErrorKind::NotFound)),
        ("device", false, Ok(PathKind::Other)),
        ("device", true, Ok(PathKind::Other)),
        ("device-link", true, Ok(PathKind::Other)),
        ("blocked", false, Err(ErrorKind::PermissionDenied)),
        ("blocked", true, Err(ErrorKind::PermissionDenied)),
    ] {
        assert_eq!(files.kind(Path::new(path), follow).map_err(|e| e.kind()), expected, "{path} {follow}");
    }
}

#[test]
fn reads_and_presence_distinguish_other_from_unreachable() {
    for (name, entry, exists, error) in [
        ("device", ScriptedPath::Other, true, ErrorKind::Other),
        ("blocked", ScriptedPath::Unreachable(ErrorKind::PermissionDenied), false, ErrorKind::PermissionDenied),
    ] {
        let files = ScriptedGitFiles::new(vec![(name.into(), entry)], None);
        let path = Path::new(name);
        assert_eq!(files.exists(path), exists, "{name}");
        assert_eq!(files.read_bytes(path).unwrap_err().kind(), error, "{name}");
        assert_eq!(files.read_dir(path).unwrap_err().kind(), error, "{name}");
    }
}

#[test]
fn unreachable_rejects_changes() {
    let path = Path::new("blocked");
    let file = Path::new("file");
    let files = ScriptedGitFiles::new(vec![
        (path.into(), ScriptedPath::Unreachable(ErrorKind::PermissionDenied)),
        (file.into(), ScriptedPath::File(vec![])),
    ], None);
    for (name, answer) in [
        ("write", files.write(path, b"x")),
        ("remove", files.remove_file(path)),
        ("rename from", files.rename(path, file)),
        ("rename to", files.rename(file, path)),
    ] {
        assert_eq!(answer.unwrap_err().kind(), ErrorKind::PermissionDenied, "{name}");
    }
}
