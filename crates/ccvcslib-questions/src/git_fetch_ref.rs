//! `git_fetch_ref`: question 68, a forced fetch of one remote ref into one local ref.

use super::classify_fetch_ref::classify_fetch_ref;
use ccvcslib_text::fetch_ref_args;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_git_run::git_run_lock_paths;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_git_run::locks_left_after;
use ccvcslib_data::{FetchOutcome, GitEnvPolicy, VcsError};
use std::path::Path;

/// `git fetch` in `dir` of `remote`'s `remote_ref` into `local_ref`, forced, with the arguments `fetch_ref_args`
/// gives (its refusals answer before git runs), read by `classify_fetch_ref`: Fetched, MissingSource, or git's own
/// failure (an unknown remote, a fetch into the checked-out branch) Failed with its exit code. A network write, so it
/// runs with no time limit (`GitLimit::Unlimited`, spec 5.3); `git_env_sets` keeps it from waiting on a credential
/// prompt. Runs with `GIT_ENV_STORED`.
/// Lock paths: `local_ref`'s, packed-refs' and shallow's (`git_run_lock_paths`), named by `locks_left_after`.
pub fn git_fetch_ref(
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    remote_ref: &str,
    local_ref: &str,
) -> Result<FetchOutcome, VcsError> {
    let args = fetch_ref_args(remote, remote_ref, local_ref)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let locks = git_run_lock_paths(policy, dir, false, &[local_ref.to_string()], true, false)?;
    let reply = locks_left_after(&locks, || git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited));
    classify_fetch_ref(reply, remote_ref)
}
