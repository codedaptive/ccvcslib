//! `git_resolve_revision`: the commit a user-given name refers to.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::is_option_like::is_option_like;
use super::optional_revision_reply::optional_revision_reply;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-parse --verify --quiet <name>^{commit}` in `dir`, read by `optional_revision_reply`: None when the name
/// names no commit (git exits 1). A name `is_option_like` is None without running git. The fork's `refExists` (4fdda779
/// src/extensions/queries/blast/diff.ts:142-145), with `GIT_READ_CONFIG` and then `core.quotePath=false` as the
/// fork's runner sets it. Bounded, with `GIT_ENV_STORED` (so the commit is the stored one) and `GIT_READ_ENV` as the
/// run's own variables.
pub(crate) fn git_resolve_revision(policy: GitEnvPolicy, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
    if is_option_like(name) {
        return Ok(None);
    }
    let commit = format!("{name}^{{commit}}");
    let rev_parse = ["-c", "core.quotePath=false", "rev-parse", "--verify", "--quiet", &commit];
    let args = [GIT_READ_CONFIG.as_slice(), &rev_parse].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    optional_revision_reply(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded))
}
