// codechi:test zut
use crate::git_sparse_leaves_out;
use ccvcslib_data::VcsError::Failed;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn reads_patterns() {
    for path in ["", "/", "/x", "a//", "a//b", "./a", "../x", "x\0"] {
        let files = ScriptedGitFiles::new(vec![], None);
        assert_eq!(git_sparse_leaves_out(&files, Path::new("w"), path),
            Err(Failed(format!("not a usable path: {path:?}").into())), "{path:?}");
        assert!(files.asked().is_empty(), "{path:?}");
    }
    let files = ScriptedGitFiles::new(vec![], None);
    assert_eq!(git_sparse_leaves_out(&files, Path::new("w"), "f"), Err(Failed("no .git of its own".into())));
    assert_eq!(files.asked(), [Kind("w/.git".into(), true)]);
    let patterns = |text: &str| Some(File(text.as_bytes().to_vec()));
    for (label, path, data, answer) in [
        ("missing", "a/f", None, Some(false)),
        ("refused", "f", Some(Refused(ErrorKind::PermissionDenied)), None),
        ("unmatched", "x", patterns("/a/"), Some(true)),
        ("folder", "a/", patterns("/a/"), Some(false)),
        ("last negative", "f", patterns("*\n!f"), Some(true)),
        ("last positive", "f", patterns("!f\nf"), Some(false)),
        ("own first", "a/b/f", patterns("/a/b/f\n!/a/"), Some(false)),
        ("nearest", "a/b/g", patterns("/a/\n!/a/b/"), Some(true)),
        ("ancestor", "a/b/g", patterns("/a/"), Some(false)),
        ("depth", "a/b/f.txt", patterns("*.txt"), Some(false)),
        ("anchored", "b/a/f.txt", patterns("a/*.txt"), Some(true)),
        ("cone", "a/b/f", patterns("/*\n!/*/\n/a/\n!/a/*/\n/a/b/"), Some(false)),
        ("no cone", "a/b/f", patterns("/a/**/f"), Some(false)),
    ] {
        let mut tree = vec![("w/.git".into(), File(b"gitdir: admin".to_vec()))];
        let file = Path::new("w").join("admin").join("info").join("sparse-checkout");
        if let Some(data) = data { tree.push((file.clone(), data)); }
        let files = ScriptedGitFiles::new(tree, None);
        let result = git_sparse_leaves_out(&files, Path::new("w"), path);
        match answer {
            Some(value) => assert_eq!(result, Ok(value), "{label}"),
            None => assert!(matches!(result, Err(Failed(e)) if e.message.contains(&file.display().to_string()))),
        }
        assert_eq!(files.asked(), [Kind("w/.git".into(), true), ReadBytes("w/.git".into()), ReadBytes(file)], "{label}");
    }
}
