// codechi:test zut
use crate::read_dot_git_entry;
use ccvcslib_data::DotGitEntry::{Absent, Folder, Pointer};
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn reads_entry() {
    use ScriptedPath::{File, Refused};
    for (label, entry, read, answer) in [
        ("missing", None, false, Absent),
        ("directory", Some(ScriptedPath::Folder(vec![])), false, Folder),
        ("unreadable", Some(Refused(ErrorKind::PermissionDenied)), true, Absent),
        ("text", Some(File(b"  gitdir: ../repo  \nsecond line\n".to_vec())), true,
            Pointer("  gitdir: ../repo  \nsecond line\n".into())),
        ("lossy", Some(File(b"gitdir: \xff\n".to_vec())), true, Pointer("gitdir: \u{fffd}\n".into())),
        ("truncated", Some(File(b"gitdir: a\xe2\x82b\n".to_vec())), true, Pointer("gitdir: a\u{fffd}b\n".into())),
    ] {
        let files = ScriptedGitFiles::new(entry.map(|e| ("w/.git".into(), e)).into_iter().collect(), None);
        assert_eq!(read_dot_git_entry(&files, Path::new("w")), answer, "{label}");
        let mut calls = vec![Kind("w/.git".into(), true)];
        if read { calls.push(ReadBytes("w/.git".into())); }
        assert_eq!(files.asked(), calls, "{label}");
    }
}
