//! `git_system_version`: the version the git program reports, read against the write floor.
//!
//! No sibling unit tests: it only runs git and reads its reply, refusing nothing before the run; the reading's table
//! checks `found` and `meets_write_floor` against git's own output.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::read_system_version;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, SystemVersion, VcsError};
use std::path::Path;

/// One bounded run in `dir` of `git version`, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, as every read runs, and `GIT_ENV_STORED`, as every question runs, and `GIT_READ_ENV`. The reply is
/// read by `reply_utf8_line` (one trailing line feed stripped; empty or not UTF-8 is Failed) and then by
/// `read_system_version`; a line it cannot read is Failed("git version not readable: <line, quoted>").
pub fn git_system_version(policy: GitEnvPolicy, dir: &Path) -> Result<SystemVersion, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["version"]].concat();
    let line = reply_utf8_line(git_run_with_input(
        dir,
        &args,
        policy,
        &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(),
        None,
        GitLimit::Bounded,
    ))?;
    read_system_version(&line).ok_or_else(|| VcsError::Failed(format!("git version not readable: {line:?}").into()))
}
