use crate::read_request;
use ccvcslib_run_api::GitRun;
use crate::file_bytes_at_revision_reply;
use ccvcslib_text::is_option_like;
use ccvcslib_text::is_revision_id;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git -c core.quotePath=false show <revision>:./<path>` in `dir`, read by `file_bytes_at_revision_reply`: `./`
/// makes `path` relative to `dir`. The revision must be an object id (`is_revision_id`), checked before git runs; a
/// path `is_option_like` is then None without running git. `core.quotePath=false` as the fork's runner
/// (4fdda779 src/extensions/queries/shared/git.ts) sets it. `git_file_at_revision` reads its text through this.
pub fn git_file_bytes_at_revision(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    revision: &Revision,
    path: &str,
) -> Result<Option<Vec<u8>>, VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    if is_option_like(path) {
        return Ok(None);
    }
    let object = format!("{}:./{path}", revision.0);
    file_bytes_at_revision_reply(run.reply(&read_request(dir, &["-c", "core.quotePath=false", "show", &object], policy))?)
}
