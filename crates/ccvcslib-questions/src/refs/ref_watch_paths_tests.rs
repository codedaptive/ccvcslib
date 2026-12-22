// codechi:test zut
use super::ref_watch_paths;
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedPath::{File, Folder}};
use std::path::{Path, PathBuf};

#[test]
fn watches_ref() {
    for (name, tree, expected) in [
        ("refs/heads/f", vec![("main/refs/heads/f".into(), File(vec![]))], vec!["main/refs/heads/f"]),
        ("refs/heads/topic/f", vec![
            ("main/refs".into(), Folder(vec![])),
            ("main/refs/heads".into(), Folder(vec![])),
            ("main/packed-refs".into(), File(vec![])),
        ], vec!["main/refs/heads", "main/packed-refs"]),
        ("refs/worktree/f", vec![
            ("admin/refs/worktree/f".into(), File(vec![])),
            ("main/packed-refs".into(), File(vec![])),
        ], vec!["admin/refs/worktree/f", "main/packed-refs"]),
    ] {
        let files = ScriptedGitFiles::new(tree, None);
        let paths = ref_watch_paths(&files, Path::new("admin"), Path::new("main"), name);
        assert_eq!(paths, expected.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}");
    }
}
