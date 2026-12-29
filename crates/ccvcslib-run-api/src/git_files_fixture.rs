use crate::{GitFiles, ScriptedPath};
use std::path::{Path, PathBuf};

pub trait GitFilesFixture {
    type Files: GitFiles;

    fn temp_dir(&self) -> PathBuf;
    fn cwd(&self) -> PathBuf;
    fn root(&self) -> &Path;
    fn files(&self, paths: Vec<(PathBuf, ScriptedPath)>) -> Self::Files;
    #[cfg(unix)]
    fn can_refuse(&self) -> bool;
    #[cfg(unix)]
    fn assert_cycle(&self, error: &std::io::Error);
    fn with_home(&self, home: Option<&Path>, check: impl FnOnce(Self::Files));
}
