// codechi:test zut
use crate::{git_files_contract, GitFilesFixture, ScriptedGitFiles, ScriptedPath};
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
