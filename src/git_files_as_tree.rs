//! `git_files_as_tree`: every file of a working copy written as one tree object, on a temporary index.
//! Its refusals before git runs are covered by git_files_as_tree_tests.rs; what git writes by
//! tests/vcs/git_vcs_tree_writes.rs (`files_as_tree_*`).

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::is_option_like::is_option_like;
use super::reply_bytes::reply_bytes;
use super::reply_tree_id::reply_tree_id;
use super::temp_index::TempIndex;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// The tree of every file `dir`'s working copy holds that git does not ignore (tracked files, and untracked files
/// not ignored, as `add -A` takes them), starting from `base` so that paths a partial copy leaves out of its cone
/// keep `base`'s entries, minus the literal paths `excludes`, and answers its id. Refused before git runs
/// (Failed, no exit status): `base` not a full id ("not a revision id"), and an exclude that is empty, starts with
/// `-` or holds NUL, named ("not a usable exclude: ..."): git would read an empty one as the whole tree, the second
/// as an option, and cannot be given the third. Then, all bounded under `policy` with `GIT_ENV_STORED`:
/// 1. `git -c diff.autoRefreshIndex=false rev-parse --show-prefix` in `dir`: any prefix but an empty one is
///    Failed("not the top of a working copy"), before anything is written, since `add -A -- .` from a sub-folder
///    would leave out the rest of the copy.
/// 2. On one fresh `TempIndex`, with its `GIT_INDEX_FILE`, `core.splitIndex=false` and `GIT_LITERAL_PATHSPECS=1`
///    (every path is a literal name, never a pattern): `read-tree --end-of-options <base>`, `add -A -- .`, then, only when there are
///    excludes, `rm --cached -r -q --ignore-unmatch -- <excludes>...`, then `write-tree`, read by `reply_tree_id`
///    (one full id line, else Failed naming what came back).
///
/// Only objects are written: no ref moves, and the working copy's own index is not used and its files are not
/// changed; the temporary index is removed on every return. git's own failure is Failed with its exit code and
/// words, Unavailable when git cannot run.
pub(crate) fn git_files_as_tree(
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    excludes: &[String],
) -> Result<Revision, VcsError> {
    check_full_revision_id(base)?;
    if let Some(bad) = excludes.iter().find(|path| path.is_empty() || is_option_like(path) || path.contains('\0')) {
        return Err(VcsError::Failed(format!("not a usable exclude: {bad:?}").into()));
    }
    check_top(policy, dir)?;
    let temp = TempIndex::make()?;
    let env = [GIT_ENV_STORED.as_slice(), &temp.env(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    let run = |args: &[&str]| git_run_with_input(dir, args, policy, &env, None, GitLimit::Bounded);
    reply_bytes(run(&["read-tree", "--end-of-options", &base.0]))?;
    reply_bytes(run(&["add", "-A", "--", "."]))?;
    if !excludes.is_empty() {
        let mut rm = vec!["rm", "--cached", "-r", "-q", "--ignore-unmatch", "--"];
        rm.extend(excludes.iter().map(String::as_str));
        reply_bytes(run(&rm))?;
    }
    reply_tree_id(run(&["write-tree"]))
}

/// Ok when `rev-parse --show-prefix` in `dir` prints no prefix (nothing, or one line feed): `dir` is its working
/// copy's top.
fn check_top(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-prefix"]].concat();
    let prefix = reply_bytes(git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?;
    match prefix.as_slice() {
        b"" | b"\n" => Ok(()),
        _ => Err(VcsError::Failed("not the top of a working copy".into())),
    }
}
