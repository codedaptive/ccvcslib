//! `GitVcs`'s `Vcs` impl: each question delegated to its git function under the instance's policy.
//! Past the charter's 150 lines because it is one impl of one trait, each method one line of delegation.

use crate::Lineage;
use ccvcslib_questions::git_lineage;
use ccvcslib_questions::git_lineage_along;
use ccvcslib_questions::git_lineage_watch_paths;
use ccvcslib_git_run::{RealGitFiles, RealGitRun};
use ccvcslib_questions::git_add_paths;
use ccvcslib_questions::git_added_lines;
use ccvcslib_questions::git_choose_paths;
use ccvcslib_questions::git_make_empty_working_copy;
use ccvcslib_questions::git_remove_working_copy;
use ccvcslib_questions::git_sparse_off;
use ccvcslib_questions::git_fetch_ref;
use ccvcslib_questions::git_pack_store;
use ccvcslib_questions::git_system_version;
use ccvcslib_questions::git_push_refs;
use ccvcslib_questions::git_bytes_only_reached_by;
use ccvcslib_questions::git_can_replay;
use ccvcslib_questions::git_change_identity;
use ccvcslib_questions::git_changed_between;
use ccvcslib_questions::git_changes;
use ccvcslib_questions::git_checked_out;
use ccvcslib_questions::git_commit_details;
use ccvcslib_questions::git_commit_signature;
use ccvcslib_questions::git_ignore_rule_files_by_role;
use ccvcslib_questions::git_is_sparse;
use ccvcslib_questions::git_tracks_path;
use ccvcslib_questions::git_worktree_link;
use ccvcslib_questions::git_folder_ignored_files;
use ccvcslib_questions::git_folder_ignored_folders;
use ccvcslib_questions::git_head_watch_paths;
use ccvcslib_questions::git_file_kind_settings;
use ccvcslib_questions::git_config_origin;
use ccvcslib_questions::git_sparse_leaves_out;
use ccvcslib_questions::git_sparse_patterns;
use ccvcslib_questions::git_sparse_watch_paths;
use ccvcslib_questions::git_commit_index;
use ccvcslib_questions::git_commit_with_hooks;
use ccvcslib_questions::git_commit_with_hooks_signed_if_configured;
use ccvcslib_questions::git_commit_tree;
use ccvcslib_questions::git_commit_tree_signed_if_configured;
use ccvcslib_questions::git_commits_between;
use ccvcslib_questions::git_common_ancestor;
use ccvcslib_questions::git_copy_repository_at;
use ccvcslib_questions::git_dirty_paths;
use ccvcslib_questions::git_file_at_revision;
use ccvcslib_questions::git_file_bytes_at_revision;
use ccvcslib_questions::git_files;
use ccvcslib_questions::git_files_as_tree;
use ccvcslib_questions::git_files_at_revision;
use ccvcslib_questions::git_first_parent_line;
use ccvcslib_questions::git_ignore_rule_files;
use ccvcslib_questions::git_ignored_folders;
use ccvcslib_questions::git_hooks_folder;
use ccvcslib_questions::git_index_as_tree;
use ccvcslib_questions::git_index_entries;
use ccvcslib_questions::git_is_ancestor;
use ccvcslib_questions::git_is_ignored;
use ccvcslib_questions::git_is_valid_ref_name;
use ccvcslib_questions::git_listing_size;
use ccvcslib_questions::git_make_repository;
use ccvcslib_questions::git_make_working_copy_at;
use ccvcslib_questions::git_merge_base;
use ccvcslib_questions::git_merge_trees;
use ccvcslib_questions::git_message_trailers;
use ccvcslib_questions::git_message_with_trailers;
use ccvcslib_questions::git_mid_rewrite;
use ccvcslib_questions::git_move_refs;
use ccvcslib_questions::git_nested_repositories;
use ccvcslib_questions::git_nested_repository_pins;
use ccvcslib_questions::git_own_repository;
use ccvcslib_questions::git_own_store;
use ccvcslib_questions::git_partial_paths;
use ccvcslib_questions::git_put_on_branch;
use ccvcslib_questions::git_record_nested_repository;
use ccvcslib_questions::git_ref_value;
use ccvcslib_questions::git_refs_under;
use ccvcslib_questions::git_remote_push_urls;
use ccvcslib_questions::git_remote_refs;
use ccvcslib_questions::git_replay_onto;
use ccvcslib_questions::git_resolve_revision;
use ccvcslib_questions::git_revision;
use ccvcslib_questions::git_revision_distance;
use ccvcslib_questions::git_series_comparison;
use ccvcslib_questions::git_shared_store;
use ccvcslib_questions::git_sibling_working_copies;
use ccvcslib_questions::git_stage_all;
use ccvcslib_questions::{git_stored_contents, git_stored_contents_up_to};
use ccvcslib_questions::git_stored_file_size;
use ccvcslib_questions::git_track_paths_with_kinds;
use ccvcslib_questions::git_tracked_changes;
use ccvcslib_questions::git_tracked_entries;
use ccvcslib_questions::git_tree_entry;
use ccvcslib_questions::git_tree_with_paths;
use ccvcslib_questions::git_tree_of_entries;
use ccvcslib_questions::git_write_blob;
use crate::TreeEntryAt;
use ccvcslib_questions::git_move_working_copy;
use crate::MoveOutcome;
use ccvcslib_questions::git_set_index;
use ccvcslib_questions::git_write_paths_from;
use ccvcslib_questions::git_fill_working_copy;
use ccvcslib_questions::git_uncommitted_diff;
use ccvcslib_questions::git_uncommitted_diff_as_stored;
use ccvcslib_questions::git_uncommitted_paths;
use ccvcslib_questions::git_untracked_entries;
use ccvcslib_questions::git_untracked_folders;
use ccvcslib_questions::git_working_copy_changes;
use ccvcslib_questions::git_working_copy_root;
use ccvcslib_questions::git_working_tree_diff;
use crate::AddedLines;
use crate::CommitSignature;
use crate::{ConfigSetting, FileKindSettings, IgnoreRuleFile, SparsePatterns, WorktreeLink};
use crate::HooksFolder;
use crate::IndexEntry;
use crate::IndexTreeOutcome;
use crate::NestedPin;
use crate::RevisionEntry;
use crate::RevisionEntryKind;
use crate::Listing;
use crate::{MoveRefsOutcome, OperationLabel, Person, RefMove};
use crate::{MergeOutcome, ReplayOutcome, SignedCommitOutcome, SignedHookedCommit};
use crate::{Exclude, FetchOutcome, PushOutcome, PushReport, RefPush, SystemVersion};
use crate::TrackedEntry;
use crate::TreeEntry;
use crate::TreeWithPathsOutcome;
use crate::{
    ChangedPath, Changes, ChangesSince, CheckedOut, CommitDetails, GitVcs, HookedCommit, OwnRepository, RefValue,
    Revision, SeriesRange, SiblingWorkingCopy, UncommittedPath, Vcs, VcsError, WorkingCopyChanges, WorkingCopyFiles,
};
use std::path::{Path, PathBuf};

impl Vcs for GitVcs {
    /// `git_revision`; Tensile's cli asks it.
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        git_revision(&RealGitRun, self.policy, dir, &ccvcslib_text::GIT_READ_ENV)
    }

    /// `git_tracked_entries`; Tensile's cli and runners ask it.
    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        git_tracked_entries(&RealGitRun, self.policy, dir)
    }

    /// `git_make_working_copy_at`; Tensile's runners ask it when they make a scratch checkout.
    fn make_working_copy_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        git_make_working_copy_at(&RealGitRun, &RealGitFiles, self.policy, dir, revision, into)
    }

    /// `git_resolve_revision`; Tensile's runners, receipts and cli ask it (S-121).
    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_resolve_revision(&RealGitRun, self.policy, dir, name)
    }

    /// `git_changed_between`; No Tensile call site today (R-24.5 names the question).
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        git_changed_between(&RealGitRun, self.policy, dir, from, to)
    }

    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        git_changes(&RealGitRun, &ccvcslib_git_run::RealGitFiles, self.policy, dir, since)
    }

    /// `git_dirty_paths`; No Tensile call site today.
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_dirty_paths(&RealGitRun, self.policy, dir)
    }

    /// `git_tracked_changes`; Tensile's cli asks it (S-121).
    fn tracked_changes(&self, dir: &Path) -> Result<bool, VcsError> {
        git_tracked_changes(&RealGitRun, self.policy, dir)
    }

    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        git_files(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        git_is_ignored(&RealGitRun, &RealGitFiles, self.policy, dir, path)
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_ignored_folders(&RealGitRun, self.policy, dir)
    }

    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_ignore_rule_files(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    /// `git_nested_repositories`; No Tensile call site today.
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_nested_repositories(&RealGitRun, self.policy, dir)
    }

    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        Ok(git_own_repository(&RealGitFiles, dir))
    }

    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_untracked_folders(&RealGitRun, self.policy, dir)
    }

    /// `git_shared_store` (an answer that is not UTF-8 is Failed); No Tensile call site today.
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_shared_store(&RealGitRun, self.policy, dir)
    }

    /// `git_sibling_working_copies`; No Tensile call site today.
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        git_sibling_working_copies(&RealGitRun, self.policy, dir)
    }

    /// `git_working_copy_root` (an answer that is not UTF-8 is Failed); Tensile's cli and runners ask it.
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_working_copy_root(&RealGitRun, self.policy, dir)
    }

    /// `git_revision_distance`; No Tensile call site today.
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        git_revision_distance(&RealGitRun, self.policy, dir, a, b)
    }

    /// `git_common_ancestor`; No Tensile call site today (S-121).
    fn common_ancestor(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_common_ancestor(&RealGitRun, self.policy, dir, name)
    }

    fn mid_rewrite(&self, dir: &Path) -> Result<bool, VcsError> {
        Ok(git_mid_rewrite(&RealGitFiles, dir))
    }

    fn uncommitted_paths(&self, dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        git_uncommitted_paths(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    /// `git_files_at_revision`: every file, link and nested repository `revision` holds.
    fn files_at_revision(&self, dir: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        git_files_at_revision(&RealGitRun, self.policy, dir, revision)
    }

    /// `git_stored_contents`; Tensile's receipts ask it.
    fn stored_contents(&self, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        git_stored_contents(&RealGitRun, self.policy, dir, ids)
    }

    fn stored_contents_up_to(&self, dir: &Path, ids: &[String], max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        git_stored_contents_up_to(&RealGitRun, self.policy, dir, ids, max_bytes)
    }

    fn stored_file_size(&self, dir: &Path, revision: &Revision, path: &Path) -> Result<Option<u64>, VcsError> {
        git_stored_file_size(&RealGitRun, self.policy, dir, revision, path)
    }

    /// `git_file_at_revision`; tools' orphans reads pre-images through it (S-121).
    fn file_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<String>, VcsError> {
        git_file_at_revision(&RealGitRun, self.policy, dir, revision, path)
    }

    /// `git_file_bytes_at_revision`: the bytes of `path` at `revision` as git stores them; None when the revision has
    /// nothing there.
    fn file_bytes_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        git_file_bytes_at_revision(&RealGitRun, self.policy, dir, revision, path)
    }

    /// `git_added_lines`: the lines each file gained in the working tree against `base`.
    fn added_lines(&self, dir: &Path, base: &Revision, paths: &[String]) -> Result<Vec<AddedLines>, VcsError> {
        git_added_lines(&RealGitRun, self.policy, dir, base, paths)
    }

    /// `git_nested_repository_pins`; answers what Tensile's runners ask git for an index's nested repositories.
    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
        git_nested_repository_pins(&RealGitRun, self.policy, dir)
    }

    /// `git_uncommitted_diff`; answers what Tensile's runners ask git for tracked changes.
    fn uncommitted_diff(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        git_uncommitted_diff(&RealGitRun, self.policy, dir)
    }

    /// `git_make_repository`; no time limit; answers Tensile's runners making a sealed copy and its submodules.
    fn make_repository(&self, dir: &Path) -> Result<(), VcsError> {
        git_make_repository(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    fn record_nested_repository(&self, dir: &Path, path: &str, revision: &Revision) -> Result<(), VcsError> {
        git_record_nested_repository(&ccvcslib_git_run::RealGitRun, self.policy, dir, path, revision)
    }

    fn track_paths_with_kinds(&self, dir: &Path, paths: &[(String, RevisionEntryKind)]) -> Result<(), VcsError> {
        git_track_paths_with_kinds(&ccvcslib_git_run::RealGitRun, self.policy, dir, paths)
    }

    /// `git_copy_repository_at`; no time limit; answers Tensile's runners copying a submodule.
    fn copy_repository_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        git_copy_repository_at(&RealGitRun, &RealGitFiles, self.policy, dir, revision, into)
    }

    /// `git_untracked_entries`; no time limit; answers Tensile's runners' listings and its build id's untracked files.
    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_untracked_entries(&RealGitRun, self.policy, dir)
    }

    /// `git_working_tree_diff`; no time limit; answers what Tensile's build id asks git for the working tree's changes.
    fn working_tree_diff(&self, dir: &Path, base: &Revision) -> Result<Vec<u8>, VcsError> {
        git_working_tree_diff(&RealGitRun, self.policy, dir, base)
    }

    fn stage_all(&self, dir: &Path) -> Result<(), VcsError> {
        git_stage_all(&ccvcslib_git_run::RealGitRun, self.policy, dir)
    }

    fn commit_index(&self, dir: &Path, name: &str, email: &str, message: &str) -> Result<Revision, VcsError> {
        git_commit_index(&ccvcslib_git_run::RealGitRun, self.policy, dir, name, email, message)
    }

    /// `git_ref_value`: the id one full ref points at.
    fn ref_value(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_ref_value(&RealGitRun, self.policy, dir, name, &ccvcslib_text::GIT_READ_ENV)
    }

    /// `git_refs_under`: the refs whose names start with a prefix.
    fn refs_under(&self, dir: &Path, prefix: &str) -> Result<Vec<RefValue>, VcsError> {
        git_refs_under(&RealGitRun, self.policy, dir, prefix)
    }

    /// `git_is_valid_ref_name`: whether a name is a well-formed full ref name.
    fn is_valid_ref_name(&self, dir: &Path, name: &str) -> Result<bool, VcsError> {
        git_is_valid_ref_name(&RealGitRun, self.policy, dir, name)
    }

    /// `git_own_store`: the store folder of a working copy's own.
    fn own_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_own_store(&RealGitRun, self.policy, dir)
    }

    /// `git_checked_out`: the branch and commit checked out, in one git run.
    fn checked_out(&self, dir: &Path) -> Result<CheckedOut, VcsError> {
        git_checked_out(&RealGitRun, self.policy, dir)
    }

    /// `git_working_copy_changes`: the changed, untracked and conflicted paths of the whole working copy.
    fn working_copy_changes(&self, dir: &Path) -> Result<WorkingCopyChanges, VcsError> {
        git_working_copy_changes(&RealGitRun, self.policy, dir)
    }

    /// `git_partial_paths`: the cone folders of a partial working copy.
    fn partial_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_partial_paths(&RealGitRun, self.policy, dir)
    }

    /// `git_commit_details`: what one commit stores, read from the object itself, and from git's own log for its
    /// persons and for a re-encoded message.
    fn commit_details(&self, dir: &Path, commit: &Revision) -> Result<CommitDetails, VcsError> {
        git_commit_details(&RealGitRun, self.policy, dir, commit)
    }

    /// `git_commits_between`: the commits one reaches and another does not, parents first.
    fn commits_between(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        git_commits_between(&RealGitRun, self.policy, dir, base, tip)
    }

    /// `git_first_parent_line`: the first-parent line one commit has that another cannot reach.
    fn first_parent_line(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        git_first_parent_line(&RealGitRun, self.policy, dir, base, tip)
    }

    /// `git_merge_base`: the best common ancestor of two given commits.
    fn merge_base(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<Option<Revision>, VcsError> {
        git_merge_base(&RealGitRun, self.policy, dir, a, b)
    }

    /// `git_is_ancestor`: whether one commit is reachable from another.
    fn is_ancestor(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError> {
        git_is_ancestor(&RealGitRun, self.policy, dir, a, b)
    }

    /// `git_change_identity`: the stable patch id of one commit's change against its first parent.
    fn change_identity(&self, dir: &Path, commit: &Revision) -> Result<Option<String>, VcsError> {
        git_change_identity(&RealGitRun, self.policy, dir, commit)
    }

    /// `git_series_comparison`: git's range-diff of two series of commits.
    fn series_comparison(&self, dir: &Path, old: SeriesRange, new: SeriesRange) -> Result<String, VcsError> {
        git_series_comparison(&RealGitRun, self.policy, dir, old, new)
    }

    /// `git_tree_entry`: the entry at one path from the root of a tree or commit.
    fn tree_entry(&self, dir: &Path, tree: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        git_tree_entry(&RealGitRun, self.policy, dir, tree, path)
    }

    /// `git_hooks_folder`: the absolute folder git runs the hooks from, and the `core.hooksPath` value as written.
    fn hooks_folder(&self, dir: &Path) -> Result<HooksFolder, VcsError> {
        git_hooks_folder(&ccvcslib_git_run::RealGitRun, self.policy, dir)
    }

    /// `git_message_trailers`: a message's trailers, read in an empty temporary folder with no configuration file.
    fn message_trailers(&self, _dir: &Path, message: &str) -> Result<Vec<(String, String)>, VcsError> {
        git_message_trailers(&RealGitRun, self.policy, message)
    }

    /// `git_remote_refs`; the network read with no time limit.
    fn remote_refs(&self, dir: &Path, remote: &str, patterns: &[String]) -> Result<Vec<RefValue>, VcsError> {
        git_remote_refs(&ccvcslib_git_run::RealGitRun, self.policy, dir, remote, patterns)
    }

    /// `git_remote_push_urls`: a remote's push URLs as git resolves them.
    fn remote_push_urls(&self, dir: &Path, remote: &str) -> Result<Vec<String>, VcsError> {
        git_remote_push_urls(&ccvcslib_git_run::RealGitRun, self.policy, dir, remote)
    }

    /// `git_bytes_only_reached_by`: the disk bytes of the objects only the given refs reach.
    fn bytes_only_reached_by(&self, dir: &Path, refs: &[String]) -> Result<u64, VcsError> {
        git_bytes_only_reached_by(&RealGitRun, self.policy, dir, refs)
    }

    /// `git_listing_size`: the characters a listing prints, counted as git writes them.
    fn listing_size(&self, dir: &Path, listing: Listing) -> Result<u64, VcsError> {
        git_listing_size(&RealGitRun, self.policy, dir, listing)
    }

    fn move_refs(
        &self,
        dir: &Path,
        moves: &[RefMove],
        label: Option<&OperationLabel>,
    ) -> Result<MoveRefsOutcome, VcsError> {
        git_move_refs(&ccvcslib_git_run::RealGitRun, self.policy, dir, moves, label)
    }

    fn put_on_branch(&self, dir: &Path, branch: &str, label: Option<&OperationLabel>) -> Result<(), VcsError> {
        git_put_on_branch(&ccvcslib_git_run::RealGitRun, self.policy, dir, branch, label)
    }

    /// `git_commit_tree`: one bounded `commit-tree` run writing the commit object only.
    fn commit_tree(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<Revision, VcsError> {
        git_commit_tree(&ccvcslib_git_run::RealGitRun, self.policy, dir, tree, parents, message, author.as_ref(), committer.as_ref())
    }

    /// `git_commit_tree_signed_if_configured`: the bounded `commit.gpgsign` read, `commit_tree`'s run, and when
    /// signing the signing run's `commit-tree -S`.
    fn commit_tree_signed_if_configured(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<SignedCommitOutcome, VcsError> {
        let (author, committer) = (author.as_ref(), committer.as_ref());
        git_commit_tree_signed_if_configured(&ccvcslib_git_run::RealGitRun, self.policy, dir, tree, parents, message, author, committer)
    }

    /// `git_write_blob`: one bounded `hash-object -w --no-filters --stdin` run writing the blob object only.
    fn write_blob(&self, dir: &Path, bytes: &[u8]) -> Result<Revision, VcsError> {
        git_write_blob(&ccvcslib_git_run::RealGitRun, self.policy, dir, bytes)
    }

    /// `git_merge_trees`: one bounded `merge-tree --write-tree` run writing the merged tree's objects only.
    fn merge_trees(
        &self,
        dir: &Path,
        ours: &Revision,
        theirs: &Revision,
        base: Option<Revision>,
        attributes_from: &Revision,
    ) -> Result<MergeOutcome, VcsError> {
        git_merge_trees(&ccvcslib_git_run::RealGitRun, self.policy, dir, ours, theirs, base.as_ref(), attributes_from)
    }

    fn replay_onto(
        &self,
        dir: &Path,
        base: &Revision,
        tip_ref: &str,
        onto: &Revision,
        attributes_from: &Revision,
    ) -> Result<ReplayOutcome, VcsError> {
        git_replay_onto(&ccvcslib_git_run::RealGitRun, self.policy, dir, base, tip_ref, onto, attributes_from)
    }

    /// `git_can_replay`: `replay -h` read once per git program and kept.
    fn can_replay(&self, dir: &Path) -> Result<bool, VcsError> {
        git_can_replay(&RealGitRun, self.policy, dir)
    }

    /// `git_make_empty_working_copy`: one `worktree add --no-checkout` run, no file written.
    fn make_empty_working_copy(
        &self,
        dir: &Path,
        into: &Path,
        revision: &Revision,
        branch: Option<&str>,
    ) -> Result<(), VcsError> {
        git_make_empty_working_copy(&RealGitRun, &RealGitFiles, self.policy, dir, into, revision, branch)
    }

    fn choose_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        git_choose_paths(&RealGitRun, &RealGitFiles, self.policy, dir, paths)
    }

    fn add_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        git_add_paths(&RealGitRun, self.policy, dir, paths)
    }

    /// `git_remove_working_copy`: one `worktree remove` run, `--force` only when even with changes.
    fn remove_working_copy(&self, dir: &Path, copy: &Path, even_with_changes: bool) -> Result<(), VcsError> {
        git_remove_working_copy(&RealGitRun, &RealGitFiles, self.policy, dir, copy, even_with_changes)
    }

    fn sparse_off(&self, dir: &Path) -> Result<(), VcsError> {
        git_sparse_off(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    /// `git_fetch_ref`: one forced `fetch` of one refspec, writing no other ref; the network write with no time limit.
    fn fetch_ref(&self, dir: &Path, remote: &str, remote_ref: &str, local_ref: &str) -> Result<FetchOutcome, VcsError> {
        git_fetch_ref(&ccvcslib_git_run::RealGitRun, self.policy, dir, remote, remote_ref, local_ref)
    }

    fn push_refs(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        git_push_refs(&ccvcslib_git_run::RealGitRun, self.policy, dir, remote, pushes, label, false).map(|report| report.outcomes)
    }

    fn push_refs_atomic(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        git_push_refs(&ccvcslib_git_run::RealGitRun, self.policy, dir, remote, pushes, label, true).map(|report| report.outcomes)
    }

    fn push_refs_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        git_push_refs(&ccvcslib_git_run::RealGitRun, self.policy, dir, remote, pushes, label, false)
    }

    fn push_refs_atomic_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        git_push_refs(&ccvcslib_git_run::RealGitRun, self.policy, dir, remote, pushes, label, true)
    }

    /// `git_pack_store`: one `maintenance run --task=gc` with no time limit.
    fn pack_store(&self, dir: &Path) -> Result<(), VcsError> {
        git_pack_store(&ccvcslib_git_run::RealGitRun, self.policy, dir)
    }

    /// `git_files_as_tree`: the copy's files from its top, excludes left out, as a tree on a temp index from `base`.
    fn files_as_tree(&self, dir: &Path, base: &Revision, excludes: &[Exclude]) -> Result<Revision, VcsError> {
        git_files_as_tree(&ccvcslib_git_run::RealGitRun, &ccvcslib_git_run::RealGitFiles, self.policy, dir, base, excludes)
    }

    /// `git_index_as_tree`: the index as a tree, written from a copy of it, or its unmerged paths.
    fn index_as_tree(&self, dir: &Path) -> Result<IndexTreeOutcome, VcsError> {
        git_index_as_tree(&ccvcslib_git_run::RealGitRun, &ccvcslib_git_run::RealGitFiles, self.policy, dir)
    }

    /// `git_tree_with_paths`: `base`'s tree with paths taken from `from`, written on a temporary index.
    fn tree_with_paths(
        &self,
        dir: &Path,
        base: &Revision,
        from: &Revision,
        paths: &[String],
    ) -> Result<TreeWithPathsOutcome, VcsError> {
        git_tree_with_paths(&ccvcslib_git_run::RealGitRun, &ccvcslib_git_run::RealGitFiles, self.policy, dir, base, from, paths)
    }

    /// `git_tree_of_entries`: a tree of the given entries, written on a fresh temporary index.
    fn tree_of_entries(&self, dir: &Path, entries: &[TreeEntryAt]) -> Result<Revision, VcsError> {
        git_tree_of_entries(&ccvcslib_git_run::RealGitRun, &ccvcslib_git_run::RealGitFiles, self.policy, dir, entries)
    }

    /// `git_move_working_copy`: two tree checks, a refresh, a dry-run check and `read-tree -m -u`; when git refuses,
    /// three reads list every path in the way.
    fn move_working_copy(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<MoveOutcome, VcsError> {
        git_move_working_copy(&RealGitRun, self.policy, dir, from, to)
    }

    /// `git_message_with_trailers`: trailers added in an empty temporary folder with no configuration file.
    fn message_with_trailers(
        &self,
        _dir: &Path,
        message: &str,
        trailers: &[(String, String)],
    ) -> Result<String, VcsError> {
        git_message_with_trailers(&RealGitRun, self.policy, message, trailers)
    }

    /// `git_set_index`: the tree check, `read-tree --reset`, the sparse setting read and, on a partial copy, the
    /// skip-worktree marks on entries outside the cone whose files are absent from disk.
    fn set_index(&self, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
        git_set_index(&RealGitRun, &RealGitFiles, self.policy, dir, tree)
    }

    /// `git_write_paths_from`: the tree check, one `ls-tree` that refuses a path `tree` lacks, the prefetch of the
    /// paths' blobs a partial clone lacks, found with lazy fetch off (`prefetch_missing_blobs`), then one
    /// `restore --overlay` of the named paths from `tree`.
    fn write_paths_from(&self, dir: &Path, tree: &Revision, paths: &[String]) -> Result<(), VcsError> {
        git_write_paths_from(&RealGitRun, self.policy, dir, tree, paths)
    }

    /// `git_fill_working_copy`: `read-tree --reset --no-sparse-checkout HEAD`, then
    /// `checkout-index -a -f -u --ignore-skip-worktree-bits`.
    fn fill_working_copy(&self, dir: &Path) -> Result<(), VcsError> {
        git_fill_working_copy(&RealGitRun, self.policy, dir)
    }

    /// `git_system_version`: one bounded `git version`, read against the write floor 2.46.0.
    fn system_version(&self, dir: &Path) -> Result<SystemVersion, VcsError> {
        git_system_version(&RealGitRun, self.policy, dir)
    }

    /// `git_commit_with_hooks`: the private index set (no time limit), pre-commit and commit-msg through `git hook run`
    /// (each holding a slot, the hook's own questions nested below it), then a bounded `write-tree` and `commit-tree`.
    fn commit_with_hooks(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<HookedCommit, VcsError> {
        git_commit_with_hooks(
            &ccvcslib_git_run::RealGitRun, &ccvcslib_git_run::RealGitFiles,
            self.policy, dir, tree, parents, message, author.as_ref(), committer.as_ref(),
        )
    }

    /// `git_commit_with_hooks_signed_if_configured`: the bounded `commit.gpgsign` read, then `commit_with_hooks`' runs,
    /// and when signing the signing run's `commit-tree -S` after its `commit-tree`.
    fn commit_with_hooks_signed_if_configured(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<SignedHookedCommit, VcsError> {
        let (author, committer) = (author.as_ref(), committer.as_ref());
        git_commit_with_hooks_signed_if_configured(
            &ccvcslib_git_run::RealGitRun, &ccvcslib_git_run::RealGitFiles,
            self.policy, dir, tree, parents, message, author, committer,
        )
    }

    /// `git_index_entries`: one bounded `ls-files -s -z --full-name -- :/`; answers Jin's runners.
    fn index_entries(&self, dir: &Path) -> Result<Vec<IndexEntry>, VcsError> {
        git_index_entries(&RealGitRun, self.policy, dir)
    }

    /// `git_commit_signature`: a bounded cat-file --batch of the commit, then a bounded log read; answers Tao's
    /// approvals by signature.
    fn commit_signature(&self, dir: &Path, commit: &Revision) -> Result<CommitSignature, VcsError> {
        git_commit_signature(&RealGitRun, self.policy, dir, commit)
    }

    fn is_sparse(&self, dir: &Path) -> Result<bool, VcsError> {
        git_is_sparse(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    /// `git_tracks_path`: one bounded `ls-files -z --cached` of the literal path; answers Tessera's Done 9.
    fn tracks_path(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        git_tracks_path(&RealGitRun, self.policy, dir, path)
    }

    fn ignore_rule_files_by_role(&self, dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        git_ignore_rule_files_by_role(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    fn worktree_link(&self, dir: &Path) -> Result<WorktreeLink, VcsError> {
        git_worktree_link(&RealGitFiles, dir)
    }

    fn folder_ignored_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_folder_ignored_files(&RealGitFiles, dir)
    }

    fn folder_ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_folder_ignored_folders(&RealGitFiles, dir)
    }

    fn sparse_leaves_out(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        git_sparse_leaves_out(&RealGitFiles, dir, path)
    }

    fn head_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_head_watch_paths(&RealGitFiles, dir)
    }

    /// `git_file_kind_settings`: one bounded `git config --get-regexp` for `core.fileMode` and `core.symlinks`, git's
    /// defaults where unset; answers Jin.
    fn file_kind_settings(&self, dir: &Path) -> Result<FileKindSettings, VcsError> {
        git_file_kind_settings(&RealGitRun, self.policy, dir)
    }

    fn sparse_patterns(&self, dir: &Path) -> Result<SparsePatterns, VcsError> {
        git_sparse_patterns(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    fn config_origin(&self, dir: &Path, key: &str) -> Result<Option<ConfigSetting>, VcsError> {
        git_config_origin(&RealGitRun, &RealGitFiles, self.policy, dir, key)
    }

    /// `git_uncommitted_diff_as_stored`: question 21's runs with `core.fileMode` as `dir`'s configuration sets it and
    /// the objects read as stored; answers Jin.
    fn uncommitted_diff_as_stored(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        git_uncommitted_diff_as_stored(&RealGitRun, self.policy, dir)
    }

    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        git_lineage(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    fn lineage_along(&self, dir: &Path, above: &[&str]) -> Result<Lineage, VcsError> {
        git_lineage_along(&RealGitRun, &RealGitFiles, self.policy, dir, above)
    }

    fn lineage_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_lineage_watch_paths(&RealGitRun, &RealGitFiles, self.policy, dir)
    }

    fn sparse_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_sparse_watch_paths(&RealGitFiles, dir)
    }
}
