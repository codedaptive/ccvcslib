use ccvcslib_run_api::GitRun;
use crate::git_request;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use crate::read_replay_usage;
use ccvcslib_data::ReplayUsage;
use ccvcslib_text::run_failure;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static KEPT: Mutex<Option<(PathBuf, ReplayUsage)>> = Mutex::new(None);

pub(crate) fn git_replay_usage(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<ReplayUsage, VcsError> {
    let program = run.program()?;
    let mut kept = KEPT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, usage)) = kept.as_ref().filter(|(path, _)| *path == program) {
        return Ok(*usage);
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["replay", "-h"]].concat();
    let output = run.output(&git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?;
    let usage = read_replay_usage(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))?;
    *kept = Some((program, usage));
    Ok(usage)
}
