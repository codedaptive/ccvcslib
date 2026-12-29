// codechi:test zut
use crate::git_worktree_link;
use ccvcslib_data::WorktreeLink::{Absent, Folder, Linked, Unknown};
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn locates_worktree() {
    use ScriptedPath::{File, Link, Refused};
    let folder = || ScriptedPath::Folder(vec![]);
    let pointer = || File(b"gitdir: .././admin  \nignored".to_vec());
    let single = || Linked { admin: "alias/admin".into(), common: None };
    let linked = Linked { admin: "alias/admin".into(), common: Some("alias/main".into()) };
    let calls = [Kind("alias/w/.git".into(), false), Kind("alias/w/.git".into(), true),
        ReadBytes("alias/w/.git".into()), ReadBytes("alias/admin/commondir".into())];
    for (label, entry, common, count, expected) in [
        ("missing", None, None, 1, Absent),
        ("folder", Some(folder()), None, 2, Folder),
        ("alias", Some(Link("../../target".into())), None, 2, Folder),
        ("dangling", Some(Link("missing".into())), None, 2, Unknown),
        ("refused", Some(Refused(ErrorKind::PermissionDenied)), None, 3, Unknown),
        ("other", Some(File(b"bad\ngitdir: later".to_vec())), None, 3, Unknown),
        ("blank", Some(File(b"gitdir:  \nnext".to_vec())), None, 3, Unknown),
        ("removed", Some(pointer()), None, 4, single()),
        ("empty", Some(pointer()), Some(File(b"\nnext".to_vec())), 4, single()),
        ("unreadable", Some(pointer()), Some(Refused(ErrorKind::PermissionDenied)), 4, single()),
        ("relative", Some(pointer()), Some(File(b"../main \nignored".to_vec())), 4, linked),
    ] {
        let mut tree = vec![("target".into(), folder()), ("alias".into(), Link("physical".into()))];
        if let Some(entry) = entry { tree.push(("physical/w/.git".into(), entry)); }
        if let Some(common) = common { tree.push(("physical/admin/commondir".into(), common)); }
        let files = ScriptedGitFiles::new(tree, None);
        assert_eq!(git_worktree_link(&files, Path::new("alias/w")), Ok(expected), "{label}");
        assert_eq!(files.asked(), calls[..count], "{label}");
    }
}
