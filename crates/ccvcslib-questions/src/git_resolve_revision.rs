//! `git_resolve_revision`: the commit a user-given name refers to.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::is_option_like;
use super::optional_revision_reply::optional_revision_reply;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-parse --verify --quiet <name>^{commit}` in `dir`, read by `optional_revision_reply`: None when the name
/// names no commit (git exits 1). A name `is_option_like` is None without running git. The fork's `refExists` (4fdda779
/// src/extensions/queries/blast/diff.ts:142-145), with `GIT_READ_CONFIG` and then `core.quotePath=false` as the
/// fork's runner sets it. Bounded, with `GIT_ENV_STORED` (so the commit is the stored one) and `GIT_READ_ENV` as the
/// run's own variables.
pub fn git_resolve_revision(policy: GitEnvPolicy, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
    if is_option_like(name) {
        return Ok(None);
    }
    let commit = format!("{name}^{{commit}}");
    let rev_parse = ["-c", "core.quotePath=false", "rev-parse", "--verify", "--quiet", &commit];
    let args = [GIT_READ_CONFIG.as_slice(), &rev_parse].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    optional_revision_reply(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded))
}
