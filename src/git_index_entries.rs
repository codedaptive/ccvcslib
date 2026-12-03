//! `git_index_entries`: every entry of the git index, with its mode's kind, object id and merge stage.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its parse (`parse_index_entries`) has its own; it is
//! proved by tests/vcs/git_vcs_index_entries.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_index_entries::parse_index_entries;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, IndexEntry, VcsError};
use std::path::Path;

/// `git ls-files -s -z --full-name -- :/` in `dir`, read by `parse_index_entries`: one git call. `-s` prints each
/// entry's mode, object and stage, so an unmerged path gives one record per stage; `-z` keeps each path's bytes with
/// no quoting; `--full-name` and the `:/` pathspec (top magic) cover the whole index from any folder of the working
/// copy, paths from its top. Without `--sparse`, git expands a sparse index, so a partial copy's entries outside its
/// cone are listed. No caller value reaches git. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`)
/// before the subcommand, as every read of questions 31 and after passes it, `GIT_ENV_STORED`, so the ids are the
/// stored ones, and `GIT_READ_ENV`, so a partial clone fetches nothing; `GIT_OPTIONAL_LOCKS=0` comes from the policy
/// (`git_env_sets`), which also removes (`git_env_removes`) an inherited `GIT_LITERAL_PATHSPECS`, which would make git
/// read `:/` as a file name.
pub(crate) fn git_index_entries(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<IndexEntry>, VcsError> {
    let command = ["ls-files", "-s", "-z", "--full-name", "--", ":/"];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let reply = git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded);
    parse_index_entries(&reply_bytes(reply)?)
}
