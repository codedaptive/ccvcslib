use crate::{GitVcs, GitVcsUnder, VcsError};
use ccvcslib_git_run::run_under;

impl GitVcsUnder {
    pub(crate) fn run<T>(&self, call: impl FnOnce(&GitVcs) -> Result<T, VcsError>) -> Result<T, VcsError> {
        run_under(&self.control, || call(&self.vcs))
    }
}
