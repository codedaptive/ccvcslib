// codechi:test zut
use super::git_dirs;
use ccvcslib_data::VcsError::Failed;
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedPath::{File, Folder}};
use std::path::Path;

#[test]
fn resolves_git_dirs() {
    let link = || ("w/.git".into(), File(b"gitdir: admin".to_vec()));
    for (label, tree, expected) in [
        ("folder", vec![("w/.git".into(), Folder(vec![]))], Ok(("w/.git".into(), "w/.git".into()))),
        ("linked", vec![link(), ("w/admin/commondir".into(), File(b"../main".to_vec()))],
            Ok(("w/admin".into(), "w/main".into()))),
        ("no common", vec![link()], Ok(("w/admin".into(), "w/admin".into()))),
        ("absent", vec![], Err(Failed("no .git of its own".into()))),
        ("unknown", vec![("w/.git".into(), File(vec![]))],
            Err(Failed(if cfg!(windows) { "not a git folder or link: w\\.git" } else { "not a git folder or link: w/.git" }.into()))),
    ] {
        let files = ScriptedGitFiles::new(tree, None);
        assert_eq!(git_dirs(&files, Path::new("w")), expected, "{label}");
    }
}
