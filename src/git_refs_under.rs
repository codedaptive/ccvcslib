//! `git_refs_under`: every ref whose full name starts with a prefix, with its id.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_ref_values::parse_ref_values;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, RefValue, VcsError};
use std::path::Path;

/// `git for-each-ref --format=%(objectname) %(refname)` in `dir`, read by `parse_ref_values` and kept where the name
/// starts with `prefix` (every ref when it is empty), in git's order; an annotated tag's id is the tag's own, unpeeled.
/// The prefix is matched here, not given to git: git's patterns match whole path parts or globs, so `refs/heads/ma`
/// would list nothing there, where the question asks for every name starting with it. A non-empty `prefix` not starting
/// with `refs/` is Failed("not a full ref name") before git runs. Bounded, with `GIT_READ_CONFIG`
/// (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub(crate) fn git_refs_under(policy: GitEnvPolicy, dir: &Path, prefix: &str) -> Result<Vec<RefValue>, VcsError> {
    if !prefix.is_empty() && !prefix.starts_with("refs/") {
        return Err(VcsError::Failed("not a full ref name".into()));
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["for-each-ref", "--format=%(objectname) %(refname)"]].concat();
    let stdout = reply_bytes(git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded))?;
    let refs = parse_ref_values(&stdout, ' ')?;
    Ok(refs.into_iter().filter(|value| value.name.starts_with(prefix)).collect())
}
