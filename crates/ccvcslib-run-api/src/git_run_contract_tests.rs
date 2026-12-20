// codechi:test zut
use crate::{git_run_contract, GitAsked, GitRunFixture, GitScripted, ScriptedGitRun};
use ccvcslib_data::{CallControl, CancelHandle};
use std::path::{Path, PathBuf};

struct Script;

impl GitRunFixture for Script {
    type Runner = ScriptedGitRun;

    fn cwd(&self) -> &Path {
        Path::new("repo")
    }

    fn runner(&self, answers: Vec<GitScripted>) -> Self::Runner {
        ScriptedGitRun::new(answers)
    }

    fn asked(&self, runner: &Self::Runner) -> Option<Vec<GitAsked>> {
        Some(runner.asked())
    }

    fn short_bounds(&self, check: impl FnOnce()) {
        check();
    }

    fn under(&self, _: &CallControl, check: impl FnOnce()) -> Option<Vec<PathBuf>> {
        check();
        None
    }

    fn leave_lock(&self, _: &Path, _: &CancelHandle) {}
}

#[test]
fn scripted_git_run_meets_contract() {
    git_run_contract(&Script);
}
