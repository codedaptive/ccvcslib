//! `git_remote_refs`: the refs a remote has, matching patterns.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::is_option_like::is_option_like;
use super::is_usable_remote::is_usable_remote;
use super::parse_ref_values::parse_ref_values;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, RefValue, VcsError};
use std::path::Path;

/// `git ls-remote --end-of-options <remote> [<pattern>...]` in `dir`, read by `parse_ref_values`: the remote's refs
/// matching `patterns` (every ref, `HEAD` included, for none), in git's order, each name as git prints it (git matches
/// a pattern against the tail of a name by whole parts). An annotated tag stays unpeeled, as in `refs_under`: the
/// peeled `<name>^{}` lines git adds for one are dropped, with or without patterns. A remote git cannot reach, an
/// unknown name included, is git's own failure, Failed with its exit code (128 for an unknown name, which git takes as
/// a path). A remote `is_usable_remote` refuses is Failed("not a usable remote name"), and a pattern starting with `-`
/// Failed("not a usable ref pattern"), both before git runs. A network call, so it runs with no time limit
/// (`GitLimit::Unlimited`); `git_env_sets` keeps it from waiting on a credential prompt. Runs with `GIT_READ_CONFIG`
/// (`-c diff.autoRefreshIndex=false`) before the subcommand and `GIT_ENV_STORED`.
pub(crate) fn git_remote_refs(
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    patterns: &[String],
) -> Result<Vec<RefValue>, VcsError> {
    if !is_usable_remote(remote) {
        return Err(VcsError::Failed("not a usable remote name".into()));
    }
    if patterns.iter().any(|pattern| is_option_like(pattern)) {
        return Err(VcsError::Failed("not a usable ref pattern".into()));
    }
    let mut args = [GIT_READ_CONFIG.as_slice(), &["ls-remote", "--end-of-options", remote]].concat();
    args.extend(patterns.iter().map(String::as_str));
    let reply = git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    let refs = parse_ref_values(&reply_bytes(reply)?, '\t')?;
    Ok(refs.into_iter().filter(|value| !value.name.ends_with("^{}")).collect())
}
