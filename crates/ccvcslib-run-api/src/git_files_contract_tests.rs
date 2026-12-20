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
        ScriptedGitFiles::new(paths, None)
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
