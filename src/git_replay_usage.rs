//! `git_replay_usage`: whether this git has a replay command and whether it takes `--ref-action`, asked once per git
//! program and kept.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are `can_replay_reports_available` and
//! `replay_onto_proposes_moves_or_reports_conflicts` in `tests/vcs/git_vcs_tree_writes.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_program::git_program;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_output::git_run_output;
use super::read_replay_usage::read_replay_usage;
use super::replay_usage::ReplayUsage;
use super::run_failure::run_failure;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static KEPT: Mutex<Option<(PathBuf, ReplayUsage)>> = Mutex::new(None);

/// This git's `ReplayUsage`. The answer is kept with the git program path (`git_program`) it came from and reused
/// while `git_program` gives the same path; otherwise one bounded run under `policy` in `dir` of `git -c
/// diff.autoRefreshIndex=false replay -h` (`GIT_READ_CONFIG`, `GIT_ENV_STORED`), read by `read_replay_usage`. It
/// writes nothing. A Present or Missing answer is kept; a Failed one is not, so the next call asks again. Unavailable
/// when there is no git, Failed when it cannot be started or its wait failed (git is then stopped). The lock is held
/// through the run, so concurrent first calls run one probe.
pub(crate) fn git_replay_usage(policy: GitEnvPolicy, dir: &Path) -> Result<ReplayUsage, VcsError> {
    let program = git_program().ok_or(VcsError::Unavailable)?;
    let mut kept = KEPT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, usage)) = kept.as_ref().filter(|(path, _)| *path == program) {
        return Ok(*usage);
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["replay", "-h"]].concat();
    let output = git_run_output(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded)?;
    let usage = read_replay_usage(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))?;
    *kept = Some((program, usage));
    Ok(usage)
}
