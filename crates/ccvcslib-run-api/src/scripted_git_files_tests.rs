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
