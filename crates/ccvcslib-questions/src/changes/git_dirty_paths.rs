use ccvcslib_run_api::GitRun;
use crate::read_request;
use ccvcslib_text::parse_porcelain_status;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

/// The paths `git status` reports below `dir`, relative to `dir`, the answer the fork's `gitRepoPrefix` and
/// `collectGitStatus` give (4fdda779 src/extraction/index.ts:1510-1523, :1718-1734; the fork runs
/// `status --porcelain --no-renames -z -uall`): `rev-parse --show-prefix` (trimmed; empty at the root), then
/// Tessera's own form, `status --porcelain=v2 -z --untracked-files=all -- .`, read by `parse_porcelain_status`. Either
/// call failing is its `reply_error`.
pub fn git_dirty_paths(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let prefix = reply_text(run.reply(&read_request(dir, &["rev-parse", "--show-prefix"], policy))?)?;
    let args = ["status", "--porcelain=v2", "-z", "--untracked-files=all", "--", "."];
    let status = reply_text(run.reply(&read_request(dir, &args, policy))?)?;
    Ok(parse_porcelain_status(&status, prefix.trim()))
}
