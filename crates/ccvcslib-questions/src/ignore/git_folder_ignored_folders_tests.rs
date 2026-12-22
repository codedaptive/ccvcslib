// codechi:test zut
use super::git_folder_ignored_folders;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::path::Path;

#[test]
fn local_rules() {
    let root = Path::new("r");
    for (rules, expected) in [("", vec![]), ("cache/", vec!["src/cache".into()])] {
        let files = ScriptedGitFiles::new(vec![
            (root.into(), Folder(vec!["r/src".into()])),
            ("r/src".into(), Folder(vec!["r/src/cache".into(), "r/src/drop.o".into(), "r/src/keep.o".into()])),
            ("r/src/.gitignore".into(), File(rules.into())),
            ("r/src/cache".into(), Folder(vec![])),
            ("r/src/drop.o".into(), File(vec![])), ("r/src/keep.o".into(), File(vec![])),
        ], None);
        assert_eq!(git_folder_ignored_folders(&files, root), Ok(expected));
        assert!(files.asked().contains(&ReadBytes("r/src/.gitignore".into())));
        assert_eq!(files.asked().contains(&ReadDir("r/src/cache".into())), rules.is_empty());
    }
    let empty = ScriptedGitFiles::new(vec![(root.into(), Folder(vec![]))], None);
    assert_eq!(git_folder_ignored_folders(&empty, root), Ok(vec![]));
    assert_eq!(empty.asked(), [Kind(root.into(), true), ReadBytes("r/.gitignore".into()), ReadDir(root.into())]);
}
