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
    ($($name:ident: $explicit:expr, $operation:expr),+ $(,)?) => {$ (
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
            let (result, call) = match $operation {
                "write" => (files.write(&dest, b"x"), Write(dest.clone(), b"x".to_vec())),
                "copy" => (files.copy(&source, &dest).map(|_| ()), Copy(source.clone(), dest.clone())),
                "rename" => (files.rename(&source, &dest), Rename(source.clone(), dest.clone())),
                _ => unreachable!(),
            };
            assert_eq!(result.map_err(|e| e.kind()), Err(ErrorKind::IsADirectory));
            assert_eq!(files.read_bytes(&source).unwrap(), b"source");
            assert_eq!(files.read_bytes(&child).unwrap(), b"child");
            assert_eq!(files.read_dir(source_parent).unwrap(), vec![source.clone()]);
            assert_eq!(files.read_dir(dest_parent).unwrap(), if $explicit { vec![dest.clone()] } else { vec![] });
            assert_eq!(files.read_dir(&dest).unwrap(), vec![child.clone()]);
            assert_eq!(files.asked(), [
                call, ReadBytes(source), ReadBytes(child), ReadDir(source_parent.into()),
                ReadDir(dest_parent.into()), ReadDir(dest),
            ]);
        }
    )+};
}

rename_file_onto_folder! {
    rename_file_onto_implicit_folder: false, "rename",
    rename_file_onto_explicit_folder: true, "rename",
    rename_nonfolder_write_onto_implicit_folder: false, "write",
    rename_nonfolder_write_onto_explicit_folder: true, "write",
    rename_nonfolder_copy_onto_implicit_folder: false, "copy",
    rename_nonfolder_copy_onto_explicit_folder: true, "copy",
}

macro_rules! rename_nonfolder_onto_folder {
    ($($name:ident: $entry:expr, $kind:expr, $explicit:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            use GitFilesAsked::*;
            let source_parent = Path::new("source");
            let dest_parent = Path::new("destination");
            let source = source_parent.join("entry");
            let dest = dest_parent.join("folder");
            let child = dest.join("child");
            let mut entries = vec![
                (source_parent.into(), ScriptedPath::Folder(vec![source.clone()])),
                (dest_parent.into(), ScriptedPath::Folder(if $explicit { vec![dest.clone()] } else { vec![] })),
                (source.clone(), $entry),
                (child.clone(), ScriptedPath::File(b"child".to_vec())),
                ("target".into(), ScriptedPath::Folder(vec!["target/child".into()])),
                ("target/child".into(), ScriptedPath::File(b"target".to_vec())),
            ];
            if $explicit {
                entries.push((dest.clone(), ScriptedPath::Folder(vec![child.clone()])));
            }
            let files = ScriptedGitFiles::new(entries, None);
            assert_eq!(files.rename(&source, &dest).map_err(|e| e.kind()), Err(ErrorKind::IsADirectory));
            assert_eq!(files.kind(&source, false).unwrap(), $kind);
            let mut calls = vec![Rename(source.clone(), dest.clone()), Kind(source.clone(), false)];
            if $kind == PathKind::Link {
                assert_eq!(files.read_bytes(&source.join("child")).unwrap(), b"target");
                calls.push(ReadBytes(source.join("child")));
            }
            assert_eq!(files.read_bytes(&child).unwrap(), b"child");
            assert_eq!(files.read_bytes(Path::new("target/child")).unwrap(), b"target");
            assert_eq!(files.read_dir(source_parent).unwrap(), vec![source.clone()]);
            assert_eq!(files.read_dir(dest_parent).unwrap(), if $explicit { vec![dest.clone()] } else { vec![] });
            assert_eq!(files.read_dir(&dest).unwrap(), vec![child.clone()]);
            calls.extend([
                ReadBytes(child), ReadBytes("target/child".into()), ReadDir(source_parent.into()),
                ReadDir(dest_parent.into()), ReadDir(dest),
            ]);
            assert_eq!(files.asked(), calls);
        }
    )+};
}

rename_nonfolder_onto_folder! {
    rename_nonfolder_link_onto_implicit_folder: ScriptedPath::Link("../target".into()), PathKind::Link, false,
    rename_nonfolder_link_onto_explicit_folder: ScriptedPath::Link("../target".into()), PathKind::Link, true,
    rename_nonfolder_other_onto_implicit_folder: ScriptedPath::Other, PathKind::Other, false,
    rename_nonfolder_other_onto_explicit_folder: ScriptedPath::Other, PathKind::Other, true,
}

macro_rules! rename_nonfolder_preserves_error_precedence {
    ($($name:ident: $entry:expr, $source_blocked:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            use GitFilesAsked::*;
            let source = Path::new("source");
            let dest = Path::new("destination");
            let child = dest.join("child");
            let files = ScriptedGitFiles::new(vec![
                (source.into(), if $source_blocked { $entry } else { ScriptedPath::Other }),
                (dest.into(), if $source_blocked { ScriptedPath::Folder(vec![child.clone()]) } else { $entry }),
                (child.clone(), ScriptedPath::File(b"child".to_vec())),
            ], None);
            assert_eq!(files.rename(source, dest).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied));
            if $source_blocked {
                assert_eq!(files.read_bytes(&child).unwrap(), b"child");
                assert_eq!(files.asked(), [Rename(source.into(), dest.into()), ReadBytes(child)]);
            } else {
                assert_eq!(files.kind(source, false).unwrap(), PathKind::Other);
                assert_eq!(files.asked(), [Rename(source.into(), dest.into()), Kind(source.into(), false)]);
            }
        }
    )+};
}

rename_nonfolder_preserves_error_precedence! {
    rename_nonfolder_refused_source_before_folder: ScriptedPath::Refused(ErrorKind::PermissionDenied), true,
    rename_nonfolder_unreachable_source_before_folder: ScriptedPath::Unreachable(ErrorKind::PermissionDenied), true,
    rename_nonfolder_refused_destination: ScriptedPath::Refused(ErrorKind::PermissionDenied), false,
    rename_nonfolder_unreachable_destination: ScriptedPath::Unreachable(ErrorKind::PermissionDenied), false,
}

#[test]
fn rename_nonfolder_replaces_link_to_folder_without_following_it() {
    use GitFilesAsked::*;
    let source = Path::new("source");
    let dest = Path::new("destination");
    let files = ScriptedGitFiles::new(vec![
        (source.into(), ScriptedPath::File(b"source".to_vec())),
        (dest.into(), ScriptedPath::Link("target".into())),
        ("target".into(), ScriptedPath::Folder(vec!["target/child".into()])),
        ("target/child".into(), ScriptedPath::File(b"child".to_vec())),
    ], None);
    assert_eq!(files.rename(source, dest).map_err(|e| e.kind()), Ok(()));
    assert_eq!(files.kind(dest, false).unwrap(), PathKind::File);
    assert_eq!(files.read_bytes(dest).unwrap(), b"source");
    assert!(!files.exists(source));
    assert_eq!(files.read_dir(Path::new("target")).unwrap(), vec![PathBuf::from("target/child")]);
    assert_eq!(files.read_bytes(Path::new("target/child")).unwrap(), b"child");
    assert_eq!(files.asked(), [
        Rename(source.into(), dest.into()), Kind(dest.into(), false), ReadBytes(dest.into()),
        Exists(source.into()), ReadDir("target".into()), ReadBytes("target/child".into()),
    ]);
}

#[test]
fn rename_nonfolder_link_moves_instead_of_its_folder_target() {
    use GitFilesAsked::*;
    let source = Path::new("source");
    let dest = Path::new("destination");
    let files = ScriptedGitFiles::new(vec![
        (source.into(), ScriptedPath::Link("target".into())),
        (dest.into(), ScriptedPath::File(b"replaced".to_vec())),
        ("target".into(), ScriptedPath::Folder(vec!["target/child".into()])),
        ("target/child".into(), ScriptedPath::File(b"child".to_vec())),
    ], None);
    assert_eq!(files.rename(source, dest).map_err(|e| e.kind()), Ok(()));
    assert_eq!(files.kind(dest, false).unwrap(), PathKind::Link);
    assert_eq!(files.kind(dest, true).unwrap(), PathKind::Folder);
    assert!(!files.exists(source));
    assert_eq!(files.read_bytes(Path::new("target/child")).unwrap(), b"child");
    assert_eq!(files.asked(), [
        Rename(source.into(), dest.into()), Kind(dest.into(), false), Kind(dest.into(), true),
        Exists(source.into()), ReadBytes("target/child".into()),
    ]);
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

fn rename_folder_fixture(explicit: bool) -> ScriptedGitFiles {
    use ScriptedPath::{File, Folder, Link, Other};
    let mut entries = vec![
        ("src".into(), Folder(vec!["src/dir".into()])),
        ("dst".into(), Folder(["device", "empty", "file", "implicit", "link", "occupied", "target"].map(|name| Path::new("dst").join(name)).to_vec())),
        ("src/dir/a".into(), File(b"a".to_vec())),
        ("src/dir/sub/leaf".into(), File(b"leaf".to_vec())),
        ("dst/file".into(), File(b"file".to_vec())),
        ("dst/device".into(), Other),
        ("dst/link".into(), Link("target".into())),
        ("dst/target".into(), Folder(vec!["dst/target/kept".into()])),
        ("dst/target/kept".into(), File(b"target".to_vec())),
        ("dst/occupied".into(), Folder(vec!["dst/occupied/kept".into()])),
        ("dst/occupied/kept".into(), File(b"occupied".to_vec())),
        ("dst/implicit/kept".into(), File(b"implicit".to_vec())),
        ("dst/empty".into(), Folder(vec![])),
        ("source_alias".into(), Link("src".into())),
        ("dest_alias".into(), Link("dst".into())),
        ("inside_alias".into(), Link("src/dir".into())),
    ];
    if explicit {
        entries.push(("src/dir".into(), Folder(vec!["src/dir/a".into(), "src/dir/sub".into()])));
    }
    ScriptedGitFiles::new(entries, None)
}

macro_rules! rename_folder_refusals {
    ($($name:ident: $explicit:expr, $from:expr, $to:expr, $error:expr;)+) => {$ (
        #[test]
        fn $name() {
            let files = rename_folder_fixture($explicit);
            let from = Path::new($from);
            let to = Path::new($to);
            let result = files.rename(from, to).map_err(|error| error.kind());
            assert_eq!(files.asked(), [GitFilesAsked::Rename(from.into(), to.into())]);
            assert_eq!(files.read_dir(Path::new("src")).unwrap(), [PathBuf::from("src/dir")]);
            assert_eq!(files.read_dir(Path::new("src/dir")).unwrap(), [PathBuf::from("src/dir/a"), PathBuf::from("src/dir/sub")]);
            assert_eq!(files.read_bytes(Path::new("src/dir/a")).unwrap(), b"a");
            assert_eq!(files.read_bytes(Path::new("src/dir/sub/leaf")).unwrap(), b"leaf");
            assert_eq!(files.read_dir(Path::new("src/dir/sub")).unwrap(), [PathBuf::from("src/dir/sub/leaf")]);
            assert_eq!(files.read_dir(Path::new("dst/occupied")).unwrap(), [PathBuf::from("dst/occupied/kept")]);
            assert_eq!(files.read_dir(Path::new("dst/implicit")).unwrap(), [PathBuf::from("dst/implicit/kept")]);
            assert_eq!(files.read_dir(Path::new("dst")).unwrap(), ["device", "empty", "file", "implicit", "link", "occupied", "target"].map(|name| Path::new("dst").join(name)));
            assert_eq!(files.read_dir(Path::new("dst/empty")).unwrap(), Vec::<PathBuf>::new());
            assert_eq!(files.read_bytes(Path::new("dst/file")).unwrap(), b"file");
            assert_eq!(files.kind(Path::new("dst/device"), false).unwrap(), PathKind::Other);
            assert_eq!(files.kind(Path::new("dst/link"), false).unwrap(), PathKind::Link);
            for (path, bytes) in [("dst/target/kept", &b"target"[..]), ("dst/occupied/kept", &b"occupied"[..]), ("dst/implicit/kept", &b"implicit"[..])] {
                assert_eq!(files.read_bytes(Path::new(path)).unwrap(), bytes);
            }
            assert_eq!(result, Err($error));
        }
    )+};
}

rename_folder_refusals! {
    rename_folder_explicit_over_file: true, "src/dir", "dst/file", ErrorKind::NotADirectory;
    rename_folder_implicit_over_file: false, "src/dir", "dst/file", ErrorKind::NotADirectory;
    rename_folder_over_other: true, "src/dir", "dst/device", ErrorKind::NotADirectory;
    rename_folder_over_final_link: true, "src/dir", "dst/link", ErrorKind::NotADirectory;
    rename_folder_explicit_over_nonempty_explicit: true, "src/dir", "dst/occupied", ErrorKind::DirectoryNotEmpty;
    rename_folder_implicit_over_nonempty_explicit: false, "src/dir", "dst/occupied", ErrorKind::DirectoryNotEmpty;
    rename_folder_explicit_over_implicit: true, "src/dir", "dst/implicit", ErrorKind::DirectoryNotEmpty;
    rename_folder_implicit_over_implicit: false, "src/dir", "dst/implicit", ErrorKind::DirectoryNotEmpty;
    rename_folder_alias_over_nonempty: true, "source_alias/dir", "dest_alias/occupied", ErrorKind::DirectoryNotEmpty;
    rename_folder_explicit_into_descendant: true, "src/dir", "src/dir/sub/new", ErrorKind::InvalidInput;
    rename_folder_implicit_into_descendant: false, "src/dir", "src/dir/sub/new", ErrorKind::InvalidInput;
    rename_folder_into_existing_descendant: true, "src/dir", "src/dir/sub", ErrorKind::InvalidInput;
    rename_folder_alias_into_descendant: true, "source_alias/dir", "inside_alias/new", ErrorKind::InvalidInput;
}

macro_rules! rename_folder_moves {
    ($($name:ident: $explicit:expr, $from:expr, $to:expr, $dest:expr;)+) => {$ (
        #[test]
        fn $name() {
            let files = rename_folder_fixture($explicit);
            let from = Path::new($from);
            let to = Path::new($to);
            let dest = Path::new($dest);
            assert_eq!(files.rename(from, to).map_err(|error| error.kind()), Ok(()));
            assert_eq!(files.asked(), [GitFilesAsked::Rename(from.into(), to.into())]);
            assert_eq!(files.read_dir(Path::new("src")).unwrap(), Vec::<PathBuf>::new());
            let mut parent = files.read_dir(Path::new("dst")).unwrap();
            parent.sort();
            let mut expected = ["device", "empty", "file", "implicit", "link", "occupied", "target"].map(|name| Path::new("dst").join(name)).to_vec();
            if dest != Path::new("dst/empty") {
                expected.push(dest.into());
                expected.sort();
            }
            assert_eq!(parent, expected);
            let mut children = files.read_dir(dest).unwrap();
            children.sort();
            assert_eq!(children, [dest.join("a"), dest.join("sub")]);
            assert_eq!(files.read_dir(&dest.join("sub")).unwrap(), [dest.join("sub/leaf")]);
            assert_eq!(files.read_bytes(&dest.join("a")).unwrap(), b"a");
            assert_eq!(files.read_bytes(&dest.join("sub/leaf")).unwrap(), b"leaf");
            assert!(!files.exists(Path::new("src/dir")));
        }
    )+};
}

rename_folder_moves! {
    rename_folder_explicit_to_absent: true, "src/dir", "dst/new", "dst/new";
    rename_folder_implicit_to_absent: false, "src/dir", "dst/new", "dst/new";
    rename_folder_explicit_over_empty: true, "src/dir", "dst/empty", "dst/empty";
    rename_folder_implicit_over_empty: false, "src/dir", "dst/empty", "dst/empty";
    rename_folder_alias_move: false, "source_alias/dir", "dest_alias/empty", "dst/empty";
}

macro_rules! rename_folder_same_resolved_path {
    ($($name:ident: $explicit:expr;)+) => {$ (
        #[test]
        fn $name() {
            let files = rename_folder_fixture($explicit);
            assert_eq!(files.rename(Path::new("src/dir"), Path::new("source_alias/dir")).map_err(|error| error.kind()), Ok(()));
            assert_eq!(files.asked(), [GitFilesAsked::Rename("src/dir".into(), "source_alias/dir".into())]);
            assert_eq!(files.read_dir(Path::new("src")).unwrap(), [PathBuf::from("src/dir")]);
            assert_eq!(files.read_dir(Path::new("src/dir")).unwrap(), [PathBuf::from("src/dir/a"), PathBuf::from("src/dir/sub")]);
            assert_eq!(files.read_bytes(Path::new("src/dir/sub/leaf")).unwrap(), b"leaf");
        }
    )+};
}

rename_folder_same_resolved_path! {
    rename_folder_explicit_same_resolved_path: true;
    rename_folder_implicit_same_resolved_path: false;
}

#[test]
fn rename_folder_component_prefix_is_not_descendant() {
    let files = rename_folder_fixture(true);
    let from = Path::new("src/dir");
    let to = Path::new("src/dir2");
    assert_eq!(files.rename(from, to).map_err(|error| error.kind()), Ok(()));
    assert_eq!(files.asked(), [GitFilesAsked::Rename(from.into(), to.into())]);
    assert_eq!(files.read_dir(Path::new("src")).unwrap(), [PathBuf::from("src/dir2")]);
    assert_eq!(files.read_dir(to).unwrap(), [to.join("a"), to.join("sub")]);
    assert_eq!(files.read_bytes(&to.join("sub/leaf")).unwrap(), b"leaf");
    assert!(!files.exists(from));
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

macro_rules! rename_nonfolder_to_same_path {
    ($($name:ident: $entry:expr, $kind:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            use GitFilesAsked::*;
            let folder = Path::new("folder");
            let source = folder.join("source");
            let files = ScriptedGitFiles::new(vec![
                (folder.into(), ScriptedPath::Folder(vec![])),
                (source.clone(), $entry),
                ("target".into(), ScriptedPath::Folder(vec!["target/child".into()])),
                ("target/child".into(), ScriptedPath::File(b"child".to_vec())),
            ], None);
            assert_eq!(files.rename(&source, &source).map_err(|e| e.kind()), Ok(()));
            assert_eq!(files.kind(&source, false).unwrap(), $kind);
            let mut calls = vec![Rename(source.clone(), source.clone()), Kind(source.clone(), false)];
            if $kind == PathKind::File {
                assert_eq!(files.read_bytes(&source).unwrap(), b"file");
                calls.push(ReadBytes(source.clone()));
            }
            if $kind == PathKind::Link {
                assert_eq!(files.kind(&source, true).unwrap(), PathKind::Folder);
                assert_eq!(files.read_bytes(&source.join("child")).unwrap(), b"child");
                calls.extend([Kind(source.clone(), true), ReadBytes(source.join("child"))]);
            }
            assert_eq!(files.read_dir(folder).unwrap(), Vec::<PathBuf>::new());
            assert_eq!(files.read_bytes(Path::new("target/child")).unwrap(), b"child");
            calls.extend([ReadDir(folder.into()), ReadBytes("target/child".into())]);
            assert_eq!(files.asked(), calls);
        }
    )+};
}

rename_nonfolder_to_same_path! {
    rename_nonfolder_unlisted_file_to_same_path: ScriptedPath::File(b"file".to_vec()), PathKind::File,
    rename_nonfolder_link_to_same_path_preserves_its_contents: ScriptedPath::Link("../target".into()), PathKind::Link,
    rename_nonfolder_other_to_same_path_preserves_its_contents: ScriptedPath::Other, PathKind::Other,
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
    for dest in [Path::new("explicit"), dir, alias] {
        assert_eq!(files.write(dest, b"x").unwrap_err().kind(), ErrorKind::IsADirectory, "{dest:?}");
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
