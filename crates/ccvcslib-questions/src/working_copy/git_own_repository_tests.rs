// codechi:test zut
use crate::git_own_repository;
use ccvcslib_data::OwnRepository::{self, Embedded, OtherWorkingCopy};
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn classifies_entry() {
    let pointer = |text: &[u8]| Some(File(text.to_vec()));
    let link = || Some(Link("../target".into()));
    for (label, entry, target, read, answer) in [
        ("missing", None, None, false, OwnRepository::None),
        ("dangling", link(), None, false, OwnRepository::None),
        ("linked other", link(), Some(Other), false, OwnRepository::None),
        ("folder", Some(Folder(vec![])), None, false, Embedded),
        ("linked folder", link(), Some(Folder(vec![])), false, Embedded),
        ("linked file", link(), pointer(b"gitdir: .git/worktrees/w"), true, OtherWorkingCopy),
        ("refused", Some(Refused(ErrorKind::PermissionDenied)), None, true, Embedded),
        ("submodule", pointer(b"gitdir: ../.git/modules/sub\n"), None, true, Embedded),
        ("worktree", pointer(b"gitdir: /r/.git/worktrees/w\n"), None, true, OtherWorkingCopy),
        ("windows", pointer(br"gitdir: C:\r\.git\modules\m\worktrees\w"), None, true, OtherWorkingCopy),
        ("other text", pointer(b"nothing\n"), None, true, Embedded),
        ("bad prefix", pointer(b"\xff\xfe junk\ngitdir: /r/.git/worktrees/w"), None, true, OtherWorkingCopy),
        ("bad target", pointer(b"gitdir: /r/.git/worktrees/\xff"), None, true, OtherWorkingCopy),
        ("newline", pointer(b"gitdir:\n/r/.git/worktrees/w"), None, true, OtherWorkingCopy),
        ("no slash", pointer(b"gitdir: /r/.git/worktrees"), None, true, Embedded),
        ("slash", pointer(b"gitdir: /r/.git/worktrees/"), None, true, OtherWorkingCopy),
        ("partial", pointer(b"gitdir: /r/x.git/worktrees/w"), None, true, Embedded),
        ("empty module", pointer(b"gitdir: /r/.git/modules//worktrees/w"), None, true, Embedded),
        ("first", pointer(b"gitdir: .git/worktrees/w"), None, true, OtherWorkingCopy),
        ("nested", pointer(b"gitdir: .git/modules/a/b/worktrees/w"), None, true, Embedded),
        ("module", pointer(b"gitdir: .git/modules/m/worktrees/w"), None, true, OtherWorkingCopy),
    ] {
        let mut tree = vec![];
        if let Some(entry) = entry { tree.push(("w/.git".into(), entry)); }
        if let Some(target) = target { tree.push(("target".into(), target)); }
        let files = ScriptedGitFiles::new(tree, None);
        assert_eq!(git_own_repository(&files, Path::new("w")), answer, "{label}");
        let mut calls = vec![Kind("w/.git".into(), true)];
        if read { calls.push(ReadBytes("w/.git".into())); }
        assert_eq!(files.asked(), calls, "{label}");
    }
}
