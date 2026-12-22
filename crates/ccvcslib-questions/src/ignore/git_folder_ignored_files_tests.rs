// codechi:test zut
use super::git_folder_ignored_files;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::path::Path;

#[test]
fn local_rules() {
    let root = Path::new("r");
    for (rules, expected) in [("", vec![]), ("*.o\n!keep.o", vec!["src/drop.o".into()])] {
        let files = ScriptedGitFiles::new(vec![
            (root.into(), Folder(vec!["r/src".into()])),
            ("r/src".into(), Folder(vec!["r/src/cache".into(), "r/src/drop.o".into(), "r/src/keep.o".into()])),
            ("r/src/.gitignore".into(), File(rules.into())),
            ("r/src/cache".into(), Folder(vec![])),
            ("r/src/drop.o".into(), File(vec![])), ("r/src/keep.o".into(), File(vec![])),
        ], None);
        assert_eq!(git_folder_ignored_files(&files, root), Ok(expected));
        assert!(files.asked().contains(&ReadBytes("r/src/.gitignore".into())));
        assert!(files.asked().contains(&Kind("r/src/drop.o".into(), false)));
    }
    let empty = ScriptedGitFiles::new(vec![(root.into(), Folder(vec![]))], None);
    assert_eq!(git_folder_ignored_files(&empty, root), Ok(vec![]));
    assert_eq!(empty.asked(), [Kind(root.into(), true), ReadBytes("r/.gitignore".into()), ReadDir(root.into())]);
}
