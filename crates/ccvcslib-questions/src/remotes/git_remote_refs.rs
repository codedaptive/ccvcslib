//! `git_remote_refs`: the refs a remote has, matching patterns.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::is_option_like;
use ccvcslib_text::is_usable_remote;
use ccvcslib_text::parse_ref_values;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, RefValue, VcsError};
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
pub fn git_remote_refs(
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
