use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_text::read_system_version;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, SystemVersion, VcsError};
use std::path::Path;

/// One bounded run in `dir` of `git version`, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, as every read runs, and `GIT_ENV_STORED`, as every question runs, and `GIT_READ_ENV`. The reply is
/// read by `reply_utf8_line` (one trailing line feed stripped; empty or not UTF-8 is Failed) and then by
/// `read_system_version`; a line it cannot read is Failed("git version not readable: <line, quoted>").
pub fn git_system_version(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<SystemVersion, VcsError> {
    let line = reply_utf8_line(run.reply(&read_request(dir, &["version"], policy))?)?;
    read_system_version(&line).ok_or_else(|| VcsError::Failed(format!("git version not readable: {line:?}").into()))
}
