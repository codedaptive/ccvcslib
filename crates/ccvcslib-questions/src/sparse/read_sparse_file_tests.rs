// codechi:test zut
use super::read_sparse_file::read_sparse_file;
use ccvcslib_data::VcsError::Failed;
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[test]
fn read_sparse_file_contract() {
    let dir = Path::new("w");
    let git = (dir.join(".git"), Folder(vec![]));
    let file = dir.join(".git/info/sparse-checkout");
    let denied = if cfg!(windows) {
        r"cannot read w\.git\info\sparse-checkout: permission denied"
    } else {
        "cannot read w/.git/info/sparse-checkout: permission denied"
    };
    for (tree, expected) in [
        (
            vec![git.clone(), (file.clone(), File(b"a\n".to_vec()))],
            Ok(Some((PathBuf::from("w/.git/info/sparse-checkout"), b"a\n".to_vec()))),
        ),
        (vec![git.clone()], Ok(None)),
        (vec![git, (file, Refused(ErrorKind::PermissionDenied))], Err(Failed(denied.into()))),
        (vec![], Err(Failed("no .git of its own".into()))),
    ] {
        assert_eq!(read_sparse_file(&ScriptedGitFiles::new(tree, None), dir), expected);
    }
}
