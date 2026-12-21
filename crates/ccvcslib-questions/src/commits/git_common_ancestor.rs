use ccvcslib_run_api::GitRun;
use crate::read_request;
use ccvcslib_text::is_option_like;
use crate::optional_revision_reply;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git merge-base <name> HEAD` in `dir`, read by `optional_revision_reply`: None when the two share no history (git
/// exits 1). A name that names nothing is Failed (git exits 128); the fork returns null for both, and its caller asks
/// `refExists` first, so callers here ask `resolve_revision` first. A name `is_option_like` is None without running
/// git. The fork's merge-base call (4fdda779 src/extensions/queries/blast/diff.ts:181), with `core.quotePath=false`
/// as the fork's runner sets it.
pub fn git_common_ancestor(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
    if is_option_like(name) {
        return Ok(None);
    }
    let args = ["-c", "core.quotePath=false", "merge-base", name, "HEAD"];
    optional_revision_reply(run.reply(&read_request(dir, &args, policy))?)
}
