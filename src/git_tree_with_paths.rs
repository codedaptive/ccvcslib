//! `git_tree_with_paths`: one tree object written from a base tree with some paths taken from another; no ref moves.
//! Its answers before git runs are covered by git_tree_with_paths_tests.rs; what git writes by
//! tests/vcs/git_vcs_tree_writes.rs.

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::index_info_stdin::index_info_stdin;
use super::parse_tree_entry::parse_tree_entry;
use super::refuse_tree_paths::refuse_tree_paths;
use super::reply_bytes::reply_bytes;
use super::reply_tree_id::reply_tree_id;
use super::temp_index::TempIndex;
use super::{GitEnvPolicy, Revision, RevisionEntryKind, TreeEntry, TreeWithPathsOutcome, TreeWithPathsRefusal};
use super::VcsError;
use std::path::Path;

/// Writes `base`'s tree with each of `paths` taking its entry from `from` and each path `from` lacks removed, and
/// answers Tree with its id. Before anything runs: `base`, then `from`, refused by `check_full_revision_id`
/// (Failed("not a revision id"), no exit status), then `refuse_tree_paths`' refusal answered as Refused. With paths,
/// one bounded read in `dir`, `git -c diff.autoRefreshIndex=false ls-tree -z --full-tree --end-of-options <from> --
/// <paths...>`, each path's entry read by `parse_tree_entry`; a path naming a folder in `from` is
/// Refused(FolderInFrom), the first in path order. The paths `from` lacks, when there are any, get the same read on
/// `base`; one naming a folder there is Refused(FolderInBase), since removing a folder's own name would leave the
/// files under it. Both reads give `GIT_LITERAL_PATHSPECS=1` (each path names only itself) and `GIT_ENV_STORED`.
/// Then three runs, bounded but never taken as stuck, on one `TempIndex`, each with `GIT_ENV_STORED` and the temp index's `GIT_INDEX_FILE` and
/// `core.splitIndex=false`: `read-tree --end-of-options <base>`, `update-index -z --index-info` fed `index_info_stdin` (from's entry, or
/// git's remove line with base's id length), and `write-tree`, read by `reply_tree_id` (one full id line, else Failed
/// naming what came back). With no paths no read runs and the three runs answer `base`'s tree. Only objects are written:
/// the temp index is removed on every return, the working copy's index and files are untouched and no ref moves.
/// git's own failure is Failed with its exit code and words, Unavailable when there is no git; Failed too when git
/// cannot be started.
pub(crate) fn git_tree_with_paths(
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    from: &Revision,
    paths: &[String],
) -> Result<TreeWithPathsOutcome, VcsError> {
    check_full_revision_id(base)?;
    check_full_revision_id(from)?;
    if let Some(refusal) = refuse_tree_paths(paths) {
        return Ok(TreeWithPathsOutcome::Refused(refusal));
    }
    let names = paths.iter().map(String::as_str).collect::<Vec<_>>();
    let taken = if names.is_empty() { Vec::new() } else { entries_at(policy, dir, from, &names)? };
    if let Some(path) = first_folder(&names, &taken) {
        return Ok(TreeWithPathsOutcome::Refused(TreeWithPathsRefusal::FolderInFrom { path }));
    }
    let lacking = names.iter().zip(&taken).filter_map(|(name, entry)| entry.is_none().then_some(*name)).collect::<Vec<_>>();
    if !lacking.is_empty() {
        if let Some(path) = first_folder(&lacking, &entries_at(policy, dir, base, &lacking)?) {
            return Ok(TreeWithPathsOutcome::Refused(TreeWithPathsRefusal::FolderInBase { path }));
        }
    }
    let lines = names.iter().zip(&taken).map(|(name, entry)| (*name, entry.as_ref())).collect::<Vec<_>>();
    let index = TempIndex::make()?;
    let env = [GIT_ENV_STORED.as_slice(), &index.env()].concat();
    let run = |args: &[&str], input: Option<&[u8]>| {
        git_run_with_input(dir, args, policy, &env, input, GitLimit::BoundedWrite)
    };
    reply_bytes(run(&["read-tree", "--end-of-options", &base.0], None))?;
    reply_bytes(run(&["update-index", "-z", "--index-info"], Some(index_info_stdin(&lines, base.0.len()).as_slice())))?;
    Ok(TreeWithPathsOutcome::Tree(reply_tree_id(run(&["write-tree"], None))?))
}

/// The entry at each of `paths` in `tree`, in the same order, None where `tree` holds nothing: one non-recursive
/// `ls-tree` of all of them, each path's record found by `parse_tree_entry`.
fn entries_at(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[&str],
) -> Result<Vec<Option<TreeEntry>>, VcsError> {
    let command = [&["ls-tree", "-z", "--full-tree", "--end-of-options", &tree.0, "--"], paths].concat();
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    let stdout = reply_bytes(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded))?;
    paths.iter().map(|path| parse_tree_entry(&stdout, path)).collect()
}

/// The first of `paths` whose entry is a Folder.
fn first_folder(paths: &[&str], entries: &[Option<TreeEntry>]) -> Option<String> {
    let folder = |entry: &Option<TreeEntry>| entry.as_ref().is_some_and(|e| e.kind == RevisionEntryKind::Folder);
    paths.iter().zip(entries).find(|(_, entry)| folder(entry)).map(|(path, _)| path.to_string())
}
