use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --show-toplevel` in `dir`, as git prints it with one trailing line feed stripped and nothing else; an
/// empty answer, or one that is not UTF-8, is Failed. Tools ask it for the top of the working copy they work in.
pub fn git_working_copy_root(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    reply_utf8_line(run.reply(&read_request(dir, &["rev-parse", "--show-toplevel"], policy))?).map(PathBuf::from)
}
