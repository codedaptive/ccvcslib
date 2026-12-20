//! `git_revision_distance`: how many commits lie on either side of two commits.

use ccvcslib_git_run::git_run;
use ccvcslib_text::is_revision_id;
use ccvcslib_text::parse_revision_count;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-list --count <a>...<b>` in `dir`, read by `parse_revision_count`. Both revisions must be object ids
/// (`is_revision_id`), checked before git runs, so neither can reach git as an option or a revision expression.
/// Same command as the fork's `commitDistance` (4fdda779
/// src/extensions/host/worktree-lifecycle/git.ts:261); it makes no walk up to an existing folder.
pub fn git_revision_distance(
    policy: GitEnvPolicy,
    dir: &Path,
    a: &Revision,
    b: &Revision,
) -> Result<u64, VcsError> {
    if !is_revision_id(&a.0) || !is_revision_id(&b.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let range = format!("{}...{}", a.0, b.0);
    parse_revision_count(&reply_text(git_run(dir, &["rev-list", "--count", &range], policy))?)
}
