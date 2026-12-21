// codechi:test zut
use crate::{git_files_contract, GitFilesFixture, ScriptedGitFiles, ScriptedPath};
use std::path::{Path, PathBuf};

struct Script;

impl GitFilesFixture for Script {
    type Files = ScriptedGitFiles;

    fn root(&self) -> &Path {
        Path::new("root")
    }

    fn files(&self, paths: Vec<(PathBuf, ScriptedPath)>) -> Self::Files {
        ScriptedGitFiles::new(paths, None).with_temp_dir(self.temp_dir()).with_cwd(self.cwd())
    }

    fn temp_dir(&self) -> PathBuf {
        PathBuf::from("scripted-temp")
    }

    fn cwd(&self) -> PathBuf {
        PathBuf::from("scripted-cwd")
    }

    #[cfg(unix)]
    fn can_refuse(&self) -> bool {
        true
    }

    fn with_home(&self, home: Option<&Path>, check: impl FnOnce(Self::Files)) {
        check(ScriptedGitFiles::new(vec![], home.map(Path::to_owned)));
    }
}

#[test]
fn scripted_git_files_meets_contract() {
    git_files_contract(&Script);
}
