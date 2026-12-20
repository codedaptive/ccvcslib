//! `git_uncommitted_paths`: the paths git lists as uncommitted under a folder, each with its working-tree content.

use ccvcslib_text::fork_path_order;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run;
use super::git_top_level::git_top_level;
use super::path_contents_at::path_contents_at;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_text::status_paths;
use ccvcslib_data::{GitEnvPolicy, UncommittedPath, VcsError};
use std::path::Path;

/// `git status --porcelain=v1 -z --untracked-files=all --no-renames -- .` in `dir`, its paths (raw bytes, relative
/// to the top level) read by `status_paths`; none is an empty answer with no more git. Else the top level
/// (`git_top_level`), each path's content there (`path_contents_at`), the entries sorted by `fork_path_order` on the
/// path. Any failure is an Err (the fork's null hash). The fork's `computeUncommittedHash` (4fdda779
/// src/extensions/host/fresh/checkpoint.ts:196-230) less its sha256.
pub fn git_uncommitted_paths(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
    let args = ["status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames", "--", "."];
    let paths = status_paths(&reply_bytes(git_run(dir, &args, policy))?);
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let top = git_top_level(policy, dir, &GIT_READ_ENV)?;
    let contents = path_contents_at(policy, &top, &paths.iter().map(Vec::as_slice).collect::<Vec<_>>())?;
    let mut entries: Vec<UncommittedPath> =
        paths.into_iter().zip(contents).map(|(path, content)| UncommittedPath { path, content }).collect();
    entries.sort_by(|a, b| fork_path_order(&a.path, &b.path));
    Ok(entries)
}
