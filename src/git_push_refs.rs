//! `git_push_refs`: questions 69 and 69a, setting or deleting refs on a remote in one push.

use super::call_scope::CallScope;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_output::git_run_output;
use super::git_run_with_input::git_run_with_input;
use super::label_env::label_env;
use super::locks_left_after::locks_left_after;
use super::push_tracking_refs::push_tracking_refs;
use super::push_refs_args::push_refs_args;
use super::read_push_records::read_push_records;
use super::reply_error::reply_error;
use super::run_failure::run_failure;
use super::{GitEnvPolicy, OperationLabel, PushOutcome, RefPush, VcsError};
use std::path::{Path, PathBuf};

/// One `git push --porcelain` in `dir` to the remote `remote` by its name, with the arguments `push_refs_args` gives,
/// `--atomic` among them when `atomic` (question 69a: all or none), read by `read_push_records`: one outcome per push,
/// in order. In order: no pushes is an empty answer with no run and no other check, the label included; then a
/// refused label (`label_env`), then a refused input (`push_refs_args`), is Failed before git runs. The run's env is
/// `GIT_ENV_STORED` plus the label's pair, so the hooks git runs read the label. When `remote` is a configured remote's
/// name, git also moves or deletes the local remote-tracking ref its fetch refspec maps a pushed ref to (spec 69, the
/// one write beyond the question); for a URL or a path nothing is promised about tracking refs. A tracking-ref update
/// is a ref transaction, so its hooks run and read the label too. A network write, so it runs with no
/// time limit (`GitLimit::Unlimited`, spec 5.3); `git_env_sets` keeps it from waiting on a credential prompt. It reads
/// `git_run_output`, not `git_run_with_input`: git exits 1 when any ref is refused and the records are on stdout,
/// which `git_run_with_input` drops on a non-zero exit. Unavailable when there is no git, Failed when git cannot be
/// started or its wait failed (git is then stopped).
/// Lock paths: the remote-tracking refs' (`tracking_lock_paths`), named by `locks_left_after`; the remote's are its own.
pub(crate) fn git_push_refs(
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    pushes: &[RefPush],
    label: Option<&OperationLabel>,
    atomic: bool,
) -> Result<Vec<PushOutcome>, VcsError> {
    if pushes.is_empty() {
        return Ok(Vec::new());
    }
    let label = label_env(label)?;
    let args = push_refs_args(remote, pushes, atomic)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let env = [GIT_ENV_STORED.as_slice(), label.as_slice()].concat();
    let locks = tracking_lock_paths(policy, dir, remote, pushes)?;
    let run = || git_run_output(dir, &args, policy, &env, None, GitLimit::Unlimited);
    let output = locks_left_after(&locks, run)?;
    read_push_records(output.status.code(), &output.stdout, &output.stderr, pushes)
        .map_err(|error| run_failure(error, &args, &output.status))
}

/// For an armed call: one bounded `git config -z --get-regexp` of the remotes' urls and fetch refspecs (exit 1, no
/// such keys, is none; another refusal is `reply_error`'s), mapped by `push_tracking_refs` to the remote-tracking refs
/// the push moves, and their lock paths (`git_run_lock_paths`; none tracked runs no more git). Unarmed: none, no run.
fn tracking_lock_paths(policy: GitEnvPolicy, dir: &Path, remote: &str, pushes: &[RefPush]) -> Result<Vec<PathBuf>, VcsError> {
    if !CallScope::armed() {
        return Ok(Vec::new());
    }
    let args = ["config", "-z", "--get-regexp", r"^remote\..*\.(url|fetch)$"];
    let config = match git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded) {
        GitReply::Ok(bytes) => bytes,
        GitReply::Exit { status: Some(1), .. } => Vec::new(),
        other => return Err(reply_error(other)),
    };
    let remote_refs: Vec<&str> = pushes.iter().map(|push| push.remote_ref.as_str()).collect();
    git_run_lock_paths(policy, dir, false, &push_tracking_refs(&config, remote, &remote_refs), false, false)
}
