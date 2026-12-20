//! `git_tree_of_entries`: one tree object written from a list of entries; no ref moves and no index of the
//! working copy changes.
//!
//! No sibling unit tests: its refusals are `refuse_tree_entries`' (refuse_tree_entries_tests.rs) and the rest runs
//! git; its ZITs are `tree_of_entries_*` in `tests/vcs/git_vcs_tree_writes.rs`.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::index_info_stdin;
use ccvcslib_text::refuse_tree_entries;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_git_run::reply_tree_id;
use ccvcslib_git_run::TempIndex;
use ccvcslib_data::{GitEnvPolicy, Revision, TreeEntry, TreeEntryAt, VcsError};
use std::path::Path;

/// Writes the tree holding exactly `entries`, folders made from their paths' parts, and answers its id; no entries
/// answer the empty tree. Before anything runs, `refuse_tree_entries`' refusal (Failed, no exit status). Then up to
/// two runs, bounded but never taken as stuck, on a fresh, empty `TempIndex`, each with `GIT_ENV_STORED` and the
/// temp index's `GIT_INDEX_FILE` and `core.splitIndex=false`: `update-index -z --index-info` fed `index_info_stdin`
/// (each entry's mode, id and path; skipped with no entries), and `write-tree`, read by `reply_tree_id`. An id the
/// store lacks is git's own refusal at `write-tree`, Failed with its exit code and words; Unavailable when there is no
/// git; Failed too when git cannot be started. Only objects are written: the temp index is removed on every return,
/// and the working copy's index is never read or written.
pub fn git_tree_of_entries(
    policy: GitEnvPolicy,
    dir: &Path,
    entries: &[TreeEntryAt],
) -> Result<Revision, VcsError> {
    refuse_tree_entries(entries)?;
    let taken = entries.iter().map(|entry| TreeEntry { id: entry.id.clone(), kind: entry.kind }).collect::<Vec<_>>();
    let lines = entries.iter().zip(&taken).map(|(entry, taken)| (entry.path.as_str(), Some(taken))).collect::<Vec<_>>();
    let index = TempIndex::make()?;
    let env = [GIT_ENV_STORED.as_slice(), &index.env()].concat();
    let run = |args: &[&str], input: Option<&[u8]>| {
        git_run_with_input(dir, args, policy, &env, input, GitLimit::BoundedWrite)
    };
    if !lines.is_empty() {
        // Every line sets an entry, so none is a remove line and the remove line's id length is never used.
        reply_bytes(run(&["update-index", "-z", "--index-info"], Some(index_info_stdin(&lines, 0).as_slice())))?;
    }
    reply_tree_id(run(&["write-tree"], None))
}
