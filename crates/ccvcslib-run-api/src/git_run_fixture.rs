use crate::{GitAsked, GitRun, GitScripted};
use ccvcslib_data::{CallControl, CancelHandle};
use std::path::{Path, PathBuf};

pub trait GitRunFixture {
    type Runner: GitRun;

    fn cwd(&self) -> &Path;
    fn runner(&self, answers: Vec<GitScripted>) -> Self::Runner;
    fn asked(&self, runner: &Self::Runner) -> Option<Vec<GitAsked>>;
    fn short_bounds(&self, check: impl FnOnce());
    fn under(&self, control: &CallControl, check: impl FnOnce()) -> Option<Vec<PathBuf>>;
    fn leave_lock(&self, lock: &Path, stop: &CancelHandle);
}
