use ccvcslib_run_api::GitRun;
use ccvcslib_text::batch_check_missing;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_run_api::GitReply;
use ccvcslib_text::is_usable_remote;
use ccvcslib_text::listed_blob_ids;
use ccvcslib_text::parse_promisor_remote;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

const PROMISOR_KEYS: &str = r"^(extensions\.partialclone|remote\..+\.promisor)$";

pub(crate) fn prefetch_missing_blobs(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[String],
    env: &[(&str, Option<&str>)],
) -> Result<(), VcsError> {
    let check_env = [env, &[("GIT_NO_LAZY_FETCH", Some("1"))]].concat();
    let command = [GIT_READ_CONFIG.as_slice(), &["ls-tree", "-r", "-z", &tree.0, "--"]].concat();
    let args = command.into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    let listing = run.reply(&GitRequest::new(dir, &args, policy, &check_env, None, GitLimit::Unlimited))?;
    let ids = listed_blob_ids(&reply_bytes(listing)?)?;
    if ids.is_empty() {
        return Ok(());
    }
    let input = one_per_line(&ids);
    let check = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch-check"]].concat();
    let reply = run.reply(&GitRequest::new(dir, &check, policy, &check_env, Some(&input), GitLimit::Unlimited))?;
    let missing = batch_check_missing(&reply_bytes(reply)?);
    if missing.is_empty() {
        return Ok(());
    }
    let config = [GIT_READ_CONFIG.as_slice(), &["config", "-z", "--get-regexp", PROMISOR_KEYS]].concat();
    let remote = match run.reply(&GitRequest::new(dir, &config, policy, env, None, GitLimit::Unlimited))? {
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
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, false, &[], true, false, false))?;
    reply_bytes(run.locks_left_after(&locks, || run.reply(&GitRequest::new(dir, &fetch, policy, env, Some(&input), GitLimit::Unlimited))).0?)
        .map(|_| ())
}

fn one_per_line(ids: &[String]) -> Vec<u8> {
    ids.iter().flat_map(|id| [id.as_bytes(), b"\n"]).flatten().copied().collect()
}
