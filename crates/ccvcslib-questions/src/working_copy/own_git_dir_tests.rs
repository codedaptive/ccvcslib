// codechi:test zut
use crate::own_git_dir;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::path::{Path, PathBuf};

#[test]
fn resolves_entry() {
    for (label, entry, read, answer) in [
        ("missing", None, false, None),
        ("folder", Some(Folder(vec![])), false, Some("w/.git")),
        ("linked", Some(File(b"gitdir: ../main/.git/worktrees/w\n".to_vec())), true, Some("w/../main/.git/worktrees/w")),
        ("empty", Some(File(b"gitdir:  \n".to_vec())), true, None),
    ] {
        let files = ScriptedGitFiles::new(entry.map(|e| ("w/.git".into(), e)).into_iter().collect(), None);
        assert_eq!(own_git_dir(&files, Path::new("w")), answer.map(PathBuf::from), "{label}");
        let mut calls = vec![Kind("w/.git".into(), true)];
        if read { calls.push(ReadBytes("w/.git".into())); }
        assert_eq!(files.asked(), calls, "{label}");
    }
}
