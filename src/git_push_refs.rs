//! `git_push_refs`: question 69, setting or deleting refs on a remote in one push.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_output::git_run_output;
use super::label_env::label_env;
use super::push_refs_args::push_refs_args;
use super::read_push_records::read_push_records;
use super::{GitEnvPolicy, OperationLabel, PushOutcome, RefPush, VcsError};
use std::path::Path;

/// One `git push --porcelain` in `dir` to the remote `remote` by its name, with the arguments `push_refs_args` gives,
/// read by `read_push_records`: one outcome per push, in order. In order: no pushes is an empty answer with no run and
/// no other check, the label included; then a refused label (`label_env`), then a refused input (`push_refs_args`),
/// is Failed before git runs. The run's env is `GIT_ENV_STORED` plus the label's pair, so the hooks git runs read the
/// label. Git also moves or deletes the local remote-tracking ref the remote's fetch refspec maps a pushed ref to
/// (spec 69, the one write beyond the question); that update is a ref transaction, so its hooks run and read the
/// label too. A network write, so it runs with no time limit (`GitLimit::Unlimited`, spec 5.3); `git_env_sets` keeps
/// it from waiting on a credential prompt. It reads `git_run_output`, not `git_run_with_input`: git exits 1 when any
/// ref is refused and the records are on stdout, which `git_run_with_input` drops on a non-zero exit. Unavailable
/// when git cannot run.
pub(crate) fn git_push_refs(
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    pushes: &[RefPush],
    label: Option<&OperationLabel>,
) -> Result<Vec<PushOutcome>, VcsError> {
    if pushes.is_empty() {
        return Ok(Vec::new());
    }
    let label = label_env(label)?;
    let args = push_refs_args(remote, pushes)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let env = [GIT_ENV_STORED.as_slice(), label.as_slice()].concat();
    let output = git_run_output(dir, &args, policy, &env, None, GitLimit::Unlimited).ok_or(VcsError::Unavailable)?;
    read_push_records(output.status.code(), &output.stdout, &output.stderr, pushes)
}
