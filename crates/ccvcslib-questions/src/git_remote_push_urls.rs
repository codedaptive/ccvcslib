//! `git_remote_push_urls`: the URLs git would push a configured remote to.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::is_usable_remote;
use ccvcslib_text::parse_push_urls;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git remote get-url --push --all --end-of-options <remote>` in `dir`, read by `parse_push_urls`: the push URLs as
/// git resolves them (its `pushurl` values when any is set, else its `url`, with `insteadOf` and `pushInsteadOf`
/// applied), in git's order. A remote with no url answers its own name, as git does, so the list is never empty for a
/// configured remote. A remote that is not configured (a URL or a path included) is git's exit 2, Failed with that
/// code. A remote `is_usable_remote` refuses is Failed("not a usable remote name") before git runs. Bounded: it reads
/// configuration only. Runs with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand and
/// `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub fn git_remote_push_urls(policy: GitEnvPolicy, dir: &Path, remote: &str) -> Result<Vec<String>, VcsError> {
    if !is_usable_remote(remote) {
        return Err(VcsError::Failed("not a usable remote name".into()));
    }
    let command = ["remote", "get-url", "--push", "--all", "--end-of-options", remote];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    parse_push_urls(&reply_bytes(reply)?)
}
