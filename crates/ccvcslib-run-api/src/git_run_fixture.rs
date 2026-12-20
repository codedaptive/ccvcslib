use crate::{GitAsked, GitRun, GitScripted};
use std::path::Path;

pub trait GitRunFixture {
    type Runner: GitRun;

    fn cwd(&self) -> &Path;
    fn runner(&self, answers: Vec<GitScripted>) -> Self::Runner;
    fn asked(&self, runner: &Self::Runner) -> Option<Vec<GitAsked>>;
    fn short_bounds(&self, check: impl FnOnce());
}
