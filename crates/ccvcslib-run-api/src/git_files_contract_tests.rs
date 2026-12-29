// codechi:test zut
use crate::{git_files_contract, GitFiles, GitFilesAsked, GitFilesFixture, PathKind, ScriptedGitFiles, ScriptedPath};
use std::path::{Path, PathBuf};

struct Script;

impl GitFilesFixture for Script {
    type Files = ScriptedGitFiles;

    fn root(&self) -> &Path {
        Path::new(if cfg!(windows) { "C:/root" } else { "/root" })
    }

    fn files(&self, paths: Vec<(PathBuf, ScriptedPath)>) -> Self::Files {
        ScriptedGitFiles::new(paths, None).with_temp_dir(self.temp_dir()).with_cwd(self.cwd())
    }

    fn temp_dir(&self) -> PathBuf {
        PathBuf::from("scripted-temp")
    }

    fn cwd(&self) -> PathBuf {
        PathBuf::from(if cfg!(windows) { "C:/scripted-cwd" } else { "/scripted-cwd" })
    }

    #[cfg(unix)]
    fn can_refuse(&self) -> bool {
        true
    }

    #[cfg(unix)]
    fn assert_cycle(&self, error: &std::io::Error) {
        assert_eq!(error.kind(), std::io::ErrorKind::Other);
        assert_eq!(error.to_string(), "link cycle");
    }

    fn with_home(&self, home: Option<&Path>, check: impl FnOnce(Self::Files)) {
        check(ScriptedGitFiles::new(vec![], home.map(Path::to_owned)));
    }
}

#[test]
fn scripted_git_files_meets_contract() {
    git_files_contract(&Script);
}

#[test]
fn scripted_dot_lists_only_relative_children_once() {
    use GitFilesAsked::*;
    let dot = Path::new(".");
    let absolute = Script.root().join("outside");
    for (row, keys, expected) in [
        ("empty", vec![], vec![]),
        ("absolute only", vec![absolute.clone()], vec![]),
        ("mixed", vec![absolute, "dir/a".into(), "dir/sub/b".into(), "file".into()],
            vec![dot.join("dir"), dot.join("file")]),
    ] {
        let files = Script.files(keys.into_iter().map(|p| (p, ScriptedPath::File(vec![]))).collect());
        for follow in [false, true] {
            assert_eq!(files.kind(dot, follow).unwrap(), PathKind::Folder, "{row} {follow}");
        }
        assert!(files.exists(dot), "{row}");
        assert_eq!(files.canonical(dot).unwrap(), files.absolute(dot).unwrap(), "{row}");
        let mut entries = files.read_dir(dot).unwrap();
        entries.sort();
        assert_eq!(entries, expected, "{row}");
        assert_eq!(files.asked(), [
            Kind(dot.into(), false), Kind(dot.into(), true), Exists(dot.into()),
            Canonical(dot.into()), Absolute(dot.into()), ReadDir(dot.into()),
        ], "{row}");
    }
}

#[test]
fn scripted_empty_path_is_not_dot() {
    use std::io::ErrorKind::NotFound;
    let files = Script.files(vec![("child".into(), ScriptedPath::File(vec![]))]);
    let empty = Path::new("");
    assert_eq!(files.kind(empty, true).unwrap_err().kind(), NotFound);
    assert!(!files.exists(empty));
    assert_eq!(files.canonical(empty).unwrap_err().kind(), NotFound);
    assert_eq!(files.read_dir(empty).unwrap_err().kind(), NotFound);
}
