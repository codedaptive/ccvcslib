// codechi:test zut
use super::folder_entries;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn entries() {
    for (name, entry, answer) in [
        ("a/.git", Folder(vec![]), None),
        ("a/.jj", Folder(vec![]), None),
        ("a/.jj", File(vec![]), None),
        ("a/link", Link("target".into()), Some((b"sub/link".to_vec(), false))),
        ("a/dir", Folder(vec![]), Some((b"sub/dir".to_vec(), true))),
        ("a/x", File(vec![]), Some((b"sub/x".to_vec(), false))),
    ] {
        let files = ScriptedGitFiles::new(vec![
            ("a".into(), Folder(vec![name.into()])), (name.into(), entry), ("target".into(), Folder(vec![])),
        ], None);
        let actual = folder_entries(&files, Path::new("a"), b"sub").unwrap();
        let mut asked = vec![ReadDir("a".into())];
        if let Some((rel, folder)) = answer {
            assert_eq!(actual, [(name.into(), rel, folder)]);
            asked.push(Kind(name.into(), false));
        } else {
            assert!(actual.is_empty());
        }
        assert_eq!(files.asked(), asked);
    }
    for (root, name) in [(Refused(ErrorKind::PermissionDenied), "a"), (Folder(vec!["a/lost".into()]), "a/lost")] {
        let files = ScriptedGitFiles::new(vec![("a".into(), root)], None);
        assert!(matches!(folder_entries(&files, Path::new("a"), b""),
            Err(VcsError::Failed(f)) if f.message.contains(&format!("{name}:"))));
    }
}

#[cfg(windows)]
#[test]
fn entries_off_unix_name() {
    let name: std::ffi::OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0xD800]);
    let path = Path::new("a").join(name);
    let files = ScriptedGitFiles::new(vec![("a".into(), Folder(vec![path.clone()])), (path, File(vec![]))], None);
    match folder_entries(&files, Path::new("a"), b"sub") {
        Err(VcsError::Failed(failure)) => assert_eq!(failure.message, "path is not valid UTF-8: sub/\\xed\\xa0\\x80"),
        actual => panic!("{actual:?}"),
    }
}
