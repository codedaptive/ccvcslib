//! `git_system_version`: the version the git program reports, read against the write floor.
//!
//! No sibling unit tests: it only runs git and reads its reply, refusing nothing before the run; the reading's table
//! test is `src/read_system_version_tests.rs`, and its ZIT, `system_version` in `tests/vcs/git_vcs_process_cap.rs`,
//! checks `found` and `meets_write_floor` against git's own output.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::read_system_version::read_system_version;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, SystemVersion, VcsError};
use std::path::Path;

/// One bounded run in `dir` of `git version`, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, as every read runs, and `GIT_ENV_STORED`, as every question runs, and `GIT_READ_ENV`. The reply is
/// read by `reply_utf8_line` (one trailing line feed stripped; empty or not UTF-8 is Failed) and then by
/// `read_system_version`; a line it cannot read is Failed("git version not readable: <line, quoted>").
pub(crate) fn git_system_version(policy: GitEnvPolicy, dir: &Path) -> Result<SystemVersion, VcsError> {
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
