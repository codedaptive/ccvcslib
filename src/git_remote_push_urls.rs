//! `git_remote_push_urls`: the URLs git would push a configured remote to.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::is_usable_remote::is_usable_remote;
use super::parse_push_urls::parse_push_urls;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git remote get-url --push --all --end-of-options <remote>` in `dir`, read by `parse_push_urls`: the push URLs as
/// git resolves them (its `pushurl` values when any is set, else its `url`, with `insteadOf` and `pushInsteadOf`
/// applied), in git's order. A remote with no url answers its own name, as git does, so the list is never empty for a
/// configured remote. A remote that is not configured (a URL or a path included) is git's exit 2, Failed with that
/// code. A remote `is_usable_remote` refuses is Failed("not a usable remote name") before git runs. Bounded: it reads
/// configuration only. Runs with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand and
/// `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub(crate) fn git_remote_push_urls(policy: GitEnvPolicy, dir: &Path, remote: &str) -> Result<Vec<String>, VcsError> {
    if !is_usable_remote(remote) {
        return Err(VcsError::Failed("not a usable remote name".into()));
    }
    let command = ["remote", "get-url", "--push", "--all", "--end-of-options", remote];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    parse_push_urls(&reply_bytes(reply)?)
}
