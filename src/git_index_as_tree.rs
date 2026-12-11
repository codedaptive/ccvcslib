//! `git_index_as_tree`: a working copy's index written as one tree object, on a copy of that index.
//!
//! No sibling unit tests: it only runs git, refusing nothing before; its ZITs are `index_as_tree_*` in
//! `tests/vcs/git_vcs_tree_writes.rs`, and its reader `read_unmerged_paths` has its own.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::read_unmerged_paths::read_unmerged_paths;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::reply_tree_id::reply_tree_id;
use super::reply_utf8_line::reply_utf8_line;
use super::temp_index::TempIndex;
use super::{GitEnvPolicy, IndexTreeOutcome, VcsError};
use std::path::Path;

/// The tree `dir`'s working copy's index holds, as Tree, or Unmerged naming its unmerged paths. All runs bounded
/// (`write-tree` never taken as stuck) under `policy` with `GIT_ENV_STORED`:
/// 1. `TempIndex::seeded` copies the index git uses in `dir` (one `rev-parse --git-path index` read); a working copy
///    with no index file gives an empty copy, so the answer is the empty tree.
/// 2. `write-tree` in `dir` on the copy (its `GIT_INDEX_FILE`, with `core.splitIndex=false`), read by
///    `reply_tree_id`: one full id line is Tree, any other line Failed naming it.
/// 3. Only when write-tree exits non-zero with a code (one ended by a signal is `reply_error`'s Failed with its args
///    and signal, whatever the index holds): `git -c diff.autoRefreshIndex=false rev-parse --show-toplevel` in `dir`,
///    then `git -c diff.autoRefreshIndex=false ls-files --unmerged -z` with no pathspec, run in that top folder on
///    the copy, so the list covers the whole index with paths from the top (no `:/` pathspec magic), read by
///    `read_unmerged_paths` (whose Failed for a bad record is passed on). Paths listed are Unmerged; none, or
///    either read failing, is write-tree's own Failed with its exit code and words.
///
/// Only objects are written: no ref moves, and the real index and the files are untouched; the copy is removed on
/// every return. Unavailable when there is no git, Failed when git cannot be started or its wait failed (git is then
/// stopped).
pub(crate) fn git_index_as_tree(policy: GitEnvPolicy, dir: &Path) -> Result<IndexTreeOutcome, VcsError> {
    let temp = TempIndex::seeded(policy, dir, &[])?;
    let env = [GIT_ENV_STORED.as_slice(), &temp.env()].concat();
    let reply = git_run_with_input(dir, &["write-tree"], policy, &env, None, GitLimit::BoundedWrite);
    if matches!(reply, GitReply::Exit { signal: None, .. }) {
        return match list_unmerged(policy, dir, &env).map(|listing| read_unmerged_paths(&listing)) {
            Ok(Ok(paths)) if !paths.is_empty() => Ok(IndexTreeOutcome::Unmerged(paths)),
            Ok(Err(bad_record)) => Err(bad_record),
            _ => Err(reply_error(reply)),
        };
    }
    Ok(IndexTreeOutcome::Tree(reply_tree_id(reply)?))
}

/// The raw `ls-files --unmerged -z` listing of the index `env` names, run in `dir`'s working copy's top.
fn list_unmerged(policy: GitEnvPolicy, dir: &Path, env: &[(&str, Option<&str>)]) -> Result<Vec<u8>, VcsError> {
    let top = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-toplevel"]].concat();
    let top = reply_utf8_line(git_run_with_input(dir, &top, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?;
    let list = [GIT_READ_CONFIG.as_slice(), &["ls-files", "--unmerged", "-z"]].concat();
    reply_bytes(git_run_with_input(Path::new(&top), &list, policy, env, None, GitLimit::Bounded))
}
