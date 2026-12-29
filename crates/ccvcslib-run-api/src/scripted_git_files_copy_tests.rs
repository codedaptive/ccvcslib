// codechi:test zut
use crate::{GitFiles, GitFilesAsked, PathKind, ScriptedGitFiles, ScriptedPath};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

const SOURCE: &str = "source/entry";
const TARGET: &str = "source/target";

fn copy_onto_folder(entry: ScriptedPath, explicit: bool) -> (ScriptedGitFiles, Error) {
    let source = Path::new(SOURCE);
    let dest = Path::new("destination/folder");
    let child = dest.join("child");
    let listing: Vec<PathBuf> = if explicit { vec![dest.into()] } else { vec![] };
    let mut source_listing = vec![source.to_owned()];
    let mut entries = vec![
        ("destination".into(), ScriptedPath::Folder(listing.clone())),
        (child.clone(), ScriptedPath::File(b"child".to_vec())),
    ];
    if matches!(entry, ScriptedPath::Link(_)) {
        source_listing.push(TARGET.into());
        entries.push((TARGET.into(), ScriptedPath::File(b"source".to_vec())));
    }
    entries.push(("source".into(), ScriptedPath::Folder(source_listing.clone())));
    entries.push((source.into(), entry));
    if explicit {
        entries.push((dest.into(), ScriptedPath::Folder(vec![child.clone()])));
    }
    let files = ScriptedGitFiles::new(entries, None);

    let error = files.copy(source, dest).unwrap_err();

    assert_eq!(files.asked(), [GitFilesAsked::Copy(source.into(), dest.into())]);
    assert_eq!(files.kind(dest, false).unwrap(), PathKind::Folder);
    assert_eq!(files.read_dir(dest).unwrap(), std::slice::from_ref(&child));
    assert_eq!(files.read_bytes(&child).unwrap(), b"child");
    assert_eq!(files.read_dir(Path::new("source")).unwrap(), source_listing);
    assert_eq!(files.read_dir(Path::new("destination")).unwrap(), listing);
    (files, error)
}

fn assert_readable_link_rejects_folder(explicit: bool) {
    let (files, error) = copy_onto_folder(ScriptedPath::Link("target".into()), explicit);
    let source = Path::new(SOURCE);
    let target = Path::new(TARGET);

    assert_eq!(error.kind(), ErrorKind::IsADirectory);
    assert_eq!(files.kind(source, false).unwrap(), PathKind::Link);
    assert_eq!(files.canonical(source).unwrap(), Path::new("cwd").join(target));
    assert_eq!(files.kind(target, false).unwrap(), PathKind::File);
    assert_eq!(files.read_bytes(target).unwrap(), b"source");
    assert_eq!(files.read_bytes(source).unwrap(), b"source");
}

fn assert_other_reports_source_error(explicit: bool) {
    let (files, error) = copy_onto_folder(ScriptedPath::Other, explicit);
    let source = Path::new(SOURCE);

    assert_eq!(error.kind(), ErrorKind::Other);
    assert_eq!(error.to_string(), "not a file");
    assert_eq!(files.kind(source, false).unwrap(), PathKind::Other);
    assert_eq!(files.canonical(source).unwrap(), Path::new("cwd").join(source));
}

#[test]
fn copy_readable_link_onto_explicit_folder_is_a_directory() {
    assert_readable_link_rejects_folder(true);
}

#[test]
fn copy_readable_link_onto_implicit_folder_is_a_directory() {
    assert_readable_link_rejects_folder(false);
}

#[test]
fn copy_other_onto_explicit_folder_reports_the_source() {
    assert_other_reports_source_error(true);
}

#[test]
fn copy_other_onto_implicit_folder_reports_the_source() {
    assert_other_reports_source_error(false);
}
