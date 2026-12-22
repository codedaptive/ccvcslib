// codechi:test zut
use super::{git_folder_ignored_files, git_folder_ignored_folders};
use ccvcslib_data::VcsError;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::path::{Path, PathBuf};

#[test]
fn rooted_walk() {
    let root = Path::new("root");
    for tree in [vec![], vec![(root.into(), File(vec![]))]] {
        let files = ScriptedGitFiles::new(tree, None);
        assert!(matches!(git_folder_ignored_files(&files, root), Err(VcsError::Failed(f)) if f.message.contains("root")));
        assert_eq!(files.asked(), [Kind(root.into(), true)]);
    }
    for (folders, rules, expected) in [
        (false, "out/\n!out/keep\n", vec!["out/keep", "out/sub/x"]),
        (false, "*.o\n!keep.o\n", vec!["tracked.o"]),
        (false, "link\n", vec!["link"]),
        (false, "", vec![]),
        (true, "out/\nsub/\n", vec!["out"]),
        (true, "repo/\nsub/\n", vec!["out/repo", "out/sub", "repo"]),
        (true, "*.o\nlink\n", vec![]),
    ] {
        let files = ScriptedGitFiles::new(vec![
            (".gitignore".into(), File(b"*".to_vec())),
            (root.into(), Folder(vec!["root/repo".into(), "root/tracked.o".into(), "root/out".into(),
                "root/keep.o".into(), "root/link".into(), "root/.git".into()])),
            ("root/.gitignore".into(), File(rules.into())),
            ("root/.git".into(), Folder(vec![])),
            ("root/.git/index".into(), File(b"tracked.o".to_vec())),
            ("root/tracked.o".into(), File(vec![])), ("root/keep.o".into(), File(vec![])),
            ("root/link".into(), Link("root/out".into())),
            ("root/out".into(), Folder(vec!["root/out/sub".into(), "root/out/keep".into(), "root/out/repo".into()])),
            ("root/out/sub".into(), Folder(vec!["root/out/sub/x".into()])),
            ("root/out/sub/x".into(), File(vec![])), ("root/out/keep".into(), File(vec![])),
            ("root/out/repo".into(), Folder(vec!["root/out/repo/never".into()])),
            ("root/out/repo/.git".into(), File(vec![])),
            ("root/repo".into(), Folder(vec!["root/repo/never".into()])),
            ("root/repo/.git".into(), Folder(vec![])),
        ], None);
        let answer = if folders { git_folder_ignored_folders(&files, root) } else { git_folder_ignored_files(&files, root) };
        assert_eq!(answer, Ok(expected.into_iter().map(PathBuf::from).collect()), "{folders} {rules}");
        let asked = files.asked();
        assert_eq!(asked[0], Kind(root.into(), true));
        for name in [".gitignore", "root/.git/index", "root/.git/info/exclude"] {
            assert!(!asked.contains(&ReadBytes(name.into())));
        }
        for name in ["root/repo", "root/out/repo"] {
            assert!(!asked.contains(&ReadDir(name.into())));
        }
    }
}
