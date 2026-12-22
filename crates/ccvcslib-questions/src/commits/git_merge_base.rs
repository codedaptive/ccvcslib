use ccvcslib_run_api::GitRun;
use crate::read_request;
use ccvcslib_text::check_full_revision_id;
use crate::optional_revision_reply;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git merge-base --end-of-options <a> <b>` in `dir`, read by `optional_revision_reply`: the best common ancestor,
/// None when the two share no history (git exits 1). Both must be full ids (`is_full_revision_id`), else Failed("not a
/// revision id") before git runs. An unknown commit is git's own failure (exit 128), Failed with its code. Bounded,
/// with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and
/// `GIT_READ_ENV`, so the ancestry is the stored one.
pub fn git_merge_base(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    a: &Revision,
    b: &Revision,
) -> Result<Option<Revision>, VcsError> {
    check_full_revision_id(a)?;
    check_full_revision_id(b)?;
    let command = ["merge-base", "--end-of-options", &a.0, &b.0];
    optional_revision_reply(run.reply(&read_request(dir, &command, policy))?)
}
