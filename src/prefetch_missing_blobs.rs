//! `prefetch_missing_blobs`: question 63's fetch, in a git run of its own, of the named paths' blobs a partial clone
//! lacks, before its restore.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are `write_paths_from`'s in
//! `tests/vcs/git_vcs_working_copy_writes.rs`.

use super::batch_check_missing::batch_check_missing;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::is_usable_remote::is_usable_remote;
use super::listed_blob_ids::listed_blob_ids;
use super::locks_left_after::locks_left_after;
use super::parse_promisor_remote::parse_promisor_remote;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// The keys that name a partial clone's promisor remote, as `parse_promisor_remote` reads them.
const PROMISOR_KEYS: &str = r"^(extensions\.partialclone|remote\..+\.promisor)$";

/// Fetches the blobs of `paths` in `tree` that `dir`'s store lacks, so the restore after it has nothing to fetch:
/// Git for Windows 2.56.1's restore fails on its own lazy fetch, so the fetch is made here on every system. Runs, each
/// with `env` and no time limit, and each only when the one before it found something; the three reads each run
/// with `-c diff.autoRefreshIndex=false`: `ls-tree -r -z <tree> -- <paths...>` (`listed_blob_ids`) and
/// `cat-file --batch-check` of those ids (`batch_check_missing`), both with `GIT_NO_LAZY_FETCH=1` too, so on git 2.44
/// and later finding the missing blobs fetches nothing (older git ignores the variable); `config -z --get-regexp` of
/// `PROMISOR_KEYS` (`parse_promisor_remote`), whose exit 1 (no such key) or no promisor remote leaves the restore to
/// answer as git does; then git's own lazy-fetch command, `-c fetch.negotiationAlgorithm=noop fetch --no-tags
/// --no-write-fetch-head --recurse-submodules=no --filter=blob:none --stdin --end-of-options <remote>`, the missing ids
/// on stdin one per line. An id with no `:` is a refspec with no destination, so no ref moves, and
/// `--no-write-fetch-head` writes no `FETCH_HEAD`. A remote that is not `is_usable_remote` is Failed `not a usable
/// promisor remote: <name>`; a failed run is `reply_bytes`'s Failed (git's stderr), the config's other than exit 1
/// `reply_error`'s.
/// Lock paths: shallow's for the fetch (`git_run_lock_paths`, one run more when armed), named by `locks_left_after`.
pub(crate) fn prefetch_missing_blobs(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[String],
    env: &[(&str, Option<&str>)],
) -> Result<(), VcsError> {
    let check_env = [env, &[("GIT_NO_LAZY_FETCH", Some("1"))]].concat();
    let command = [GIT_READ_CONFIG.as_slice(), &["ls-tree", "-r", "-z", &tree.0, "--"]].concat();
    let args = command.into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    let listing = git_run_with_input(dir, &args, policy, &check_env, None, GitLimit::Unlimited);
    let ids = listed_blob_ids(&reply_bytes(listing)?)?;
    if ids.is_empty() {
        return Ok(());
    }
    let input = one_per_line(&ids);
    let check = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch-check"]].concat();
    let reply = git_run_with_input(dir, &check, policy, &check_env, Some(&input), GitLimit::Unlimited);
    let missing = batch_check_missing(&reply_bytes(reply)?);
    if missing.is_empty() {
        return Ok(());
    }
    let config = [GIT_READ_CONFIG.as_slice(), &["config", "-z", "--get-regexp", PROMISOR_KEYS]].concat();
    let remote = match git_run_with_input(dir, &config, policy, env, None, GitLimit::Unlimited) {
        GitReply::Ok(stdout) => parse_promisor_remote(&stdout),
        GitReply::Exit { status: Some(1), .. } => None,
        other => return Err(reply_error(other)),
    };
    let Some(remote) = remote else { return Ok(()) };
    if !is_usable_remote(&remote) {
        return Err(VcsError::Failed(format!("not a usable promisor remote: {remote}").into()));
    }
    let fetch = [
        "-c",
        "fetch.negotiationAlgorithm=noop",
        "fetch",
        "--no-tags",
        "--no-write-fetch-head",
        "--recurse-submodules=no",
        "--filter=blob:none",
        "--stdin",
        "--end-of-options",
        &remote,
    ];
    let input = one_per_line(&missing);
    let locks = git_run_lock_paths(policy, dir, false, &[], true, false)?;
    reply_bytes(locks_left_after(&locks, || git_run_with_input(dir, &fetch, policy, env, Some(&input), GitLimit::Unlimited)))
        .map(|_| ())
}

/// Each id followed by a line feed, as `cat-file --batch-check` and `fetch --stdin` read their input.
fn one_per_line(ids: &[String]) -> Vec<u8> {
    ids.iter().flat_map(|id| [id.as_bytes(), b"\n"]).flatten().copied().collect()
}
