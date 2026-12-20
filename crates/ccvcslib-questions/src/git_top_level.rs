//! `git_top_level`: the top folder of the working copy a folder is in, as the checkpoint dirty hash names it.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_run_api::GitReply;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_run_api::reply_error;
use ccvcslib_text::top_level_line;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --show-toplevel` in `dir`, read by `top_level_line` (one LF dropped, and on Windows one CR before it,
/// so a top level ending in a space keeps it; lossy UTF-8). An empty line is Failed("empty answer") as
/// `reply_utf8_line` reads one: git never
/// prints an empty top level in a working copy. The fork's `gitTopLevel` (4fdda779
/// src/extensions/host/fresh/checkpoint.ts:160-175), unlike `git_working_copy_root`, which reads strictly
/// (`reply_utf8_line`: Failed
/// on bytes that are not UTF-8) and drops no CR. Bounded, with `GIT_READ_CONFIG` before `rev-parse` and
/// `GIT_ENV_STORED` then `env` as the run's own variables: `git_uncommitted_paths` (a read) passes `GIT_READ_ENV`;
/// `git_copy_repository_at` and `git_make_working_copy_at` (writes, this their own read) pass none.
pub(crate) fn git_top_level(
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
) -> Result<PathBuf, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-toplevel"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), env].concat();
    let line = top_level_line(&reply_bytes(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded))?);
    if line.is_empty() {
        return Err(reply_error(GitReply::Ok(Vec::new())));
    }
    Ok(PathBuf::from(line))
}
