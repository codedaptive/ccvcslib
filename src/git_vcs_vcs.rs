//! `GitVcs`'s `Vcs` impl: each question delegated to its git function under the instance's policy.
//! Past the charter's 150 lines because it is one impl of one trait, each method one line of delegation.

use super::git_add_paths::git_add_paths;
use super::git_added_lines::git_added_lines;
use super::git_choose_paths::git_choose_paths;
use super::git_make_empty_working_copy::git_make_empty_working_copy;
use super::git_remove_working_copy::git_remove_working_copy;
use super::git_sparse_off::git_sparse_off;
use super::git_fetch_ref::git_fetch_ref;
use super::git_pack_store::git_pack_store;
use super::git_system_version::git_system_version;
use super::git_push_refs::git_push_refs;
use super::git_bytes_only_reached_by::git_bytes_only_reached_by;
use super::git_can_replay::git_can_replay;
use super::git_change_identity::git_change_identity;
use super::git_changed_between::git_changed_between;
use super::git_changes::git_changes;
use super::git_checked_out::git_checked_out;
use super::git_commit_details::git_commit_details;
use super::git_commit_signature::git_commit_signature;
use super::git_ignore_rule_files_by_role::git_ignore_rule_files_by_role;
use super::git_is_sparse::git_is_sparse;
use super::git_tracks_path::git_tracks_path;
use super::git_worktree_link::git_worktree_link;
use super::git_folder_ignored_files::git_folder_ignored_files;
use super::git_folder_ignored_folders::git_folder_ignored_folders;
use super::git_head_watch_paths::git_head_watch_paths;
use super::git_file_kind_settings::git_file_kind_settings;
use super::git_config_origin::git_config_origin;
use super::git_sparse_leaves_out::git_sparse_leaves_out;
use super::git_commit_index::git_commit_index;
use super::git_commit_with_hooks::git_commit_with_hooks;
use super::git_commit_with_hooks_signed_if_configured::git_commit_with_hooks_signed_if_configured;
use super::git_commit_tree::git_commit_tree;
use super::git_commit_tree_signed_if_configured::git_commit_tree_signed_if_configured;
use super::git_commits_between::git_commits_between;
use super::git_common_ancestor::git_common_ancestor;
use super::git_copy_repository_at::git_copy_repository_at;
use super::git_dirty_paths::git_dirty_paths;
use super::git_file_at_revision::git_file_at_revision;
use super::git_file_bytes_at_revision::git_file_bytes_at_revision;
use super::git_files::git_files;
use super::git_files_as_tree::git_files_as_tree;
use super::git_files_at_revision::git_files_at_revision;
use super::git_first_parent_line::git_first_parent_line;
use super::git_ignore_rule_files::git_ignore_rule_files;
use super::git_ignored_folders::git_ignored_folders;
use super::git_hooks_folder::git_hooks_folder;
use super::git_index_as_tree::git_index_as_tree;
use super::git_index_entries::git_index_entries;
use super::git_is_ancestor::git_is_ancestor;
use super::git_is_ignored::git_is_ignored;
use super::git_is_valid_ref_name::git_is_valid_ref_name;
use super::git_listing_size::git_listing_size;
use super::git_make_repository::git_make_repository;
use super::git_make_working_copy_at::git_make_working_copy_at;
use super::git_merge_base::git_merge_base;
use super::git_merge_trees::git_merge_trees;
use super::git_message_trailers::git_message_trailers;
use super::git_message_with_trailers::git_message_with_trailers;
use super::git_mid_rewrite::git_mid_rewrite;
use super::git_move_refs::git_move_refs;
use super::git_nested_repositories::git_nested_repositories;
use super::git_nested_repository_pins::git_nested_repository_pins;
use super::git_own_repository::git_own_repository;
use super::git_own_store::git_own_store;
use super::git_partial_paths::git_partial_paths;
use super::git_put_on_branch::git_put_on_branch;
use super::git_record_nested_repository::git_record_nested_repository;
use super::git_ref_value::git_ref_value;
use super::git_refs_under::git_refs_under;
use super::git_remote_push_urls::git_remote_push_urls;
use super::git_remote_refs::git_remote_refs;
use super::git_replay_onto::git_replay_onto;
use super::git_resolve_revision::git_resolve_revision;
use super::git_revision::git_revision;
use super::git_revision_distance::git_revision_distance;
use super::git_series_comparison::git_series_comparison;
use super::git_shared_store::git_shared_store;
use super::git_sibling_working_copies::git_sibling_working_copies;
use super::git_stage_all::git_stage_all;
use super::git_stored_contents::git_stored_contents;
use super::git_track_paths_with_kinds::git_track_paths_with_kinds;
use super::git_tracked_changes::git_tracked_changes;
use super::git_tracked_entries::git_tracked_entries;
use super::git_tree_entry::git_tree_entry;
use super::git_tree_with_paths::git_tree_with_paths;
use super::git_tree_of_entries::git_tree_of_entries;
use super::git_write_blob::git_write_blob;
use super::TreeEntryAt;
use super::git_move_working_copy::git_move_working_copy;
use super::MoveOutcome;
use super::git_set_index::git_set_index;
use super::git_write_paths_from::git_write_paths_from;
use super::git_fill_working_copy::git_fill_working_copy;
use super::git_uncommitted_diff::git_uncommitted_diff;
use super::git_uncommitted_diff_as_stored::git_uncommitted_diff_as_stored;
use super::git_uncommitted_paths::git_uncommitted_paths;
use super::git_untracked_entries::git_untracked_entries;
use super::git_untracked_folders::git_untracked_folders;
use super::git_working_copy_changes::git_working_copy_changes;
use super::git_working_copy_root::git_working_copy_root;
use super::git_working_tree_diff::git_working_tree_diff;
use super::AddedLines;
use super::CommitSignature;
use super::{ConfigSetting, FileKindSettings, IgnoreRuleFile, WorktreeLink};
use super::HooksFolder;
use super::IndexEntry;
use super::IndexTreeOutcome;
use super::NestedPin;
use super::RevisionEntry;
use super::RevisionEntryKind;
use super::Listing;
use super::{MoveRefsOutcome, OperationLabel, Person, RefMove};
use super::{MergeOutcome, ReplayOutcome, SignedCommitOutcome, SignedHookedCommit};
use super::{Exclude, FetchOutcome, PushOutcome, PushReport, RefPush, SystemVersion};
use super::TrackedEntry;
use super::TreeEntry;
use super::TreeWithPathsOutcome;
use super::{
    ChangedPath, Changes, ChangesSince, CheckedOut, CommitDetails, GitVcs, HookedCommit, OwnRepository, RefValue,
    Revision, SeriesRange, SiblingWorkingCopy, UncommittedPath, Vcs, VcsError, WorkingCopyChanges, WorkingCopyFiles,
};
use std::path::{Path, PathBuf};

impl Vcs for GitVcs {
    /// `git_revision`; Tensile's cli asks it.
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        git_revision(self.policy, dir, &super::git_read_env::GIT_READ_ENV)
    }

    /// `git_tracked_entries`; Tensile's cli and runners ask it.
    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        git_tracked_entries(self.policy, dir)
    }

    /// `git_make_working_copy_at`; Tensile's runners ask it when they make a scratch checkout.
    fn make_working_copy_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        git_make_working_copy_at(self.policy, dir, revision, into)
    }

    /// `git_resolve_revision`; Tensile's runners, receipts and cli ask it (S-121).
    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_resolve_revision(self.policy, dir, name)
    }

    /// `git_changed_between`; No Tensile call site today (R-24.5 names the question).
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        git_changed_between(self.policy, dir, from, to)
    }

    /// `git_changes`; No Tensile call site today (S-121).
    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        git_changes(self.policy, dir, since)
    }

    /// `git_dirty_paths`; No Tensile call site today.
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_dirty_paths(self.policy, dir)
    }

    /// `git_tracked_changes`; Tensile's cli asks it (S-121).
    fn tracked_changes(&self, dir: &Path) -> Result<bool, VcsError> {
        git_tracked_changes(self.policy, dir)
    }

    /// `git_files`; Tensile's cli asks it.
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        git_files(self.policy, dir)
    }

    /// `git_is_ignored`; No Tensile call site today.
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        git_is_ignored(self.policy, dir, path)
    }

    /// `git_ignored_folders`; No Tensile call site today.
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_ignored_folders(self.policy, dir)
    }

    /// `git_ignore_rule_files`: `<git dir>/info/exclude` (when `dir` has its own `.git`), then `core.excludesFile`;
    /// No Tensile call site today.
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_ignore_rule_files(self.policy, dir)
    }

    /// `git_nested_repositories`; No Tensile call site today.
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_nested_repositories(self.policy, dir)
    }

    /// `git_own_repository`, from the file system alone; No Tensile call site today.
    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        Ok(git_own_repository(dir))
    }

    /// `git_untracked_folders`; No Tensile call site today.
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_untracked_folders(self.policy, dir)
    }

    /// `git_shared_store` (an answer that is not UTF-8 is Failed); No Tensile call site today.
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_shared_store(self.policy, dir)
    }

    /// `git_sibling_working_copies`; No Tensile call site today.
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        git_sibling_working_copies(self.policy, dir)
    }

    /// `git_working_copy_root` (an answer that is not UTF-8 is Failed); Tensile's cli and runners ask it.
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_working_copy_root(self.policy, dir)
    }

    /// `git_revision_distance`; No Tensile call site today.
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        git_revision_distance(self.policy, dir, a, b)
    }

    /// `git_common_ancestor`; No Tensile call site today (S-121).
    fn common_ancestor(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_common_ancestor(self.policy, dir, name)
    }

    /// `git_mid_rewrite`, from the file system alone; No Tensile call site today.
    fn mid_rewrite(&self, dir: &Path) -> Result<bool, VcsError> {
        Ok(git_mid_rewrite(dir))
    }

    /// `git_uncommitted_paths`; No Tensile call site today.
    fn uncommitted_paths(&self, dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        git_uncommitted_paths(self.policy, dir)
    }

    /// `git_files_at_revision`: every file, link and nested repository `revision` holds.
    fn files_at_revision(&self, dir: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        git_files_at_revision(self.policy, dir, revision)
    }

    /// `git_stored_contents`; Tensile's receipts ask it.
    fn stored_contents(&self, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        git_stored_contents(self.policy, dir, ids)
    }

    /// `git_file_at_revision`; tools' orphans reads pre-images through it (S-121).
    fn file_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<String>, VcsError> {
        git_file_at_revision(self.policy, dir, revision, path)
    }

    /// `git_file_bytes_at_revision`: the bytes of `path` at `revision` as git stores them; None when the revision has
    /// nothing there.
    fn file_bytes_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        git_file_bytes_at_revision(self.policy, dir, revision, path)
    }

    /// `git_added_lines`: the lines each file gained in the working tree against `base`.
    fn added_lines(&self, dir: &Path, base: &Revision, paths: &[String]) -> Result<Vec<AddedLines>, VcsError> {
        git_added_lines(self.policy, dir, base, paths)
    }

    /// `git_nested_repository_pins`; answers what Tensile's runners ask git for an index's nested repositories.
    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
        git_nested_repository_pins(self.policy, dir)
    }

    /// `git_uncommitted_diff`; answers what Tensile's runners ask git for tracked changes.
    fn uncommitted_diff(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        git_uncommitted_diff(self.policy, dir)
    }

    /// `git_make_repository`; no time limit; answers Tensile's runners making a sealed copy and its submodules.
    fn make_repository(&self, dir: &Path) -> Result<(), VcsError> {
        git_make_repository(self.policy, dir)
    }

    /// `git_record_nested_repository`; no time limit; answers Tensile's runners recording a submodule.
    fn record_nested_repository(&self, dir: &Path, path: &str, revision: &Revision) -> Result<(), VcsError> {
        git_record_nested_repository(self.policy, dir, path, revision)
    }

    /// `git_track_paths_with_kinds`; its prefix read bounded, its add, listing and index write with no time limit;
    /// answers Tensile's runners adding a sealed copy's files with their kinds.
    fn track_paths_with_kinds(&self, dir: &Path, paths: &[(String, RevisionEntryKind)]) -> Result<(), VcsError> {
        git_track_paths_with_kinds(self.policy, dir, paths)
    }

    /// `git_copy_repository_at`; no time limit; answers Tensile's runners copying a submodule.
    fn copy_repository_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        git_copy_repository_at(self.policy, dir, revision, into)
    }

    /// `git_untracked_entries`; no time limit; answers Tensile's runners' listings and its build id's untracked files.
    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_untracked_entries(self.policy, dir)
    }

    /// `git_working_tree_diff`; no time limit; answers what Tensile's build id asks git for the working tree's changes.
    fn working_tree_diff(&self, dir: &Path, base: &Revision) -> Result<Vec<u8>, VcsError> {
        git_working_tree_diff(self.policy, dir, base)
    }

    /// `git_stage_all`; no time limit; answers Tao's cli recording a baseline.
    fn stage_all(&self, dir: &Path) -> Result<(), VcsError> {
        git_stage_all(self.policy, dir)
    }

    /// `git_commit_index`; the commit with no time limit and no hook run; answers Tao's cli recording a baseline.
    fn commit_index(&self, dir: &Path, name: &str, email: &str, message: &str) -> Result<Revision, VcsError> {
        git_commit_index(self.policy, dir, name, email, message)
    }

    /// `git_ref_value`: the id one full ref points at.
    fn ref_value(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_ref_value(self.policy, dir, name, &super::git_read_env::GIT_READ_ENV)
    }

    /// `git_refs_under`: the refs whose names start with a prefix.
    fn refs_under(&self, dir: &Path, prefix: &str) -> Result<Vec<RefValue>, VcsError> {
        git_refs_under(self.policy, dir, prefix)
    }

    /// `git_is_valid_ref_name`: whether a name is a well-formed full ref name.
    fn is_valid_ref_name(&self, dir: &Path, name: &str) -> Result<bool, VcsError> {
        git_is_valid_ref_name(self.policy, dir, name)
    }

    /// `git_own_store`: the store folder of a working copy's own.
    fn own_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_own_store(self.policy, dir)
    }

    /// `git_checked_out`: the branch and commit checked out, in one git run.
    fn checked_out(&self, dir: &Path) -> Result<CheckedOut, VcsError> {
        git_checked_out(self.policy, dir)
    }

    /// `git_working_copy_changes`: the changed, untracked and conflicted paths of the whole working copy.
    fn working_copy_changes(&self, dir: &Path) -> Result<WorkingCopyChanges, VcsError> {
        git_working_copy_changes(self.policy, dir)
    }

    /// `git_partial_paths`: the cone folders of a partial working copy.
    fn partial_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_partial_paths(self.policy, dir)
    }

    /// `git_commit_details`: what one commit stores, read from the object itself, and from git's own log for its
    /// persons and for a re-encoded message.
    fn commit_details(&self, dir: &Path, commit: &Revision) -> Result<CommitDetails, VcsError> {
        git_commit_details(self.policy, dir, commit)
    }

    /// `git_commits_between`: the commits one reaches and another does not, parents first.
    fn commits_between(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        git_commits_between(self.policy, dir, base, tip)
    }

    /// `git_first_parent_line`: the first-parent line one commit has that another cannot reach.
    fn first_parent_line(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        git_first_parent_line(self.policy, dir, base, tip)
    }

    /// `git_merge_base`: the best common ancestor of two given commits.
    fn merge_base(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<Option<Revision>, VcsError> {
        git_merge_base(self.policy, dir, a, b)
    }

    /// `git_is_ancestor`: whether one commit is reachable from another.
    fn is_ancestor(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError> {
        git_is_ancestor(self.policy, dir, a, b)
    }

    /// `git_change_identity`: the stable patch id of one commit's change against its first parent.
    fn change_identity(&self, dir: &Path, commit: &Revision) -> Result<Option<String>, VcsError> {
        git_change_identity(self.policy, dir, commit)
    }

    /// `git_series_comparison`: git's range-diff of two series of commits.
    fn series_comparison(&self, dir: &Path, old: SeriesRange, new: SeriesRange) -> Result<String, VcsError> {
        git_series_comparison(self.policy, dir, old, new)
    }

    /// `git_tree_entry`: the entry at one path from the root of a tree or commit.
    fn tree_entry(&self, dir: &Path, tree: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        git_tree_entry(self.policy, dir, tree, path)
    }

    /// `git_hooks_folder`: the absolute folder git runs the hooks from, and the `core.hooksPath` value as written.
    fn hooks_folder(&self, dir: &Path) -> Result<HooksFolder, VcsError> {
        git_hooks_folder(self.policy, dir)
    }

    /// `git_message_trailers`: a message's trailers, read in an empty temporary folder with no configuration file.
    fn message_trailers(&self, _dir: &Path, message: &str) -> Result<Vec<(String, String)>, VcsError> {
        git_message_trailers(self.policy, message)
    }

    /// `git_remote_refs`; the network read with no time limit.
    fn remote_refs(&self, dir: &Path, remote: &str, patterns: &[String]) -> Result<Vec<RefValue>, VcsError> {
        git_remote_refs(self.policy, dir, remote, patterns)
    }

    /// `git_remote_push_urls`: a remote's push URLs as git resolves them.
    fn remote_push_urls(&self, dir: &Path, remote: &str) -> Result<Vec<String>, VcsError> {
        git_remote_push_urls(self.policy, dir, remote)
    }

    /// `git_bytes_only_reached_by`: the disk bytes of the objects only the given refs reach.
    fn bytes_only_reached_by(&self, dir: &Path, refs: &[String]) -> Result<u64, VcsError> {
        git_bytes_only_reached_by(self.policy, dir, refs)
    }

    /// `git_listing_size`: the characters a listing prints, counted as git writes them.
    fn listing_size(&self, dir: &Path, listing: Listing) -> Result<u64, VcsError> {
        git_listing_size(self.policy, dir, listing)
    }

    /// `git_move_refs`: one `update-ref --stdin -z` transaction, the refs read back only when git refuses it.
    fn move_refs(
        &self,
        dir: &Path,
        moves: &[RefMove],
        label: Option<&OperationLabel>,
    ) -> Result<MoveRefsOutcome, VcsError> {
        git_move_refs(self.policy, dir, moves, label)
    }

    /// `git_put_on_branch`: the branch read, then `symbolic-ref HEAD` pointed at it.
    fn put_on_branch(&self, dir: &Path, branch: &str, label: Option<&OperationLabel>) -> Result<(), VcsError> {
        git_put_on_branch(self.policy, dir, branch, label)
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
        git_commit_tree(self.policy, dir, tree, parents, message, author.as_ref(), committer.as_ref())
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
        git_commit_tree_signed_if_configured(self.policy, dir, tree, parents, message, author, committer)
    }

    /// `git_write_blob`: one bounded `hash-object -w --no-filters --stdin` run writing the blob object only.
    fn write_blob(&self, dir: &Path, bytes: &[u8]) -> Result<Revision, VcsError> {
        git_write_blob(self.policy, dir, bytes)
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
        git_merge_trees(self.policy, dir, ours, theirs, base.as_ref(), attributes_from)
    }

    fn replay_onto(
        &self,
        dir: &Path,
        base: &Revision,
        tip_ref: &str,
        onto: &Revision,
        attributes_from: &Revision,
    ) -> Result<ReplayOutcome, VcsError> {
        git_replay_onto(self.policy, dir, base, tip_ref, onto, attributes_from)
    }

    /// `git_can_replay`: `replay -h` read once per git program and kept.
    fn can_replay(&self, dir: &Path) -> Result<bool, VcsError> {
        git_can_replay(self.policy, dir)
    }

    /// `git_make_empty_working_copy`: one `worktree add --no-checkout` run, no file written.
    fn make_empty_working_copy(
        &self,
        dir: &Path,
        into: &Path,
        revision: &Revision,
        branch: Option<&str>,
    ) -> Result<(), VcsError> {
        git_make_empty_working_copy(self.policy, dir, into, revision, branch)
    }

    /// `git_choose_paths`: `sparse-checkout set --cone`, the index path read, and `read-tree -m -u HEAD` only with no
    /// index.
    fn choose_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        git_choose_paths(self.policy, dir, paths)
    }

    /// `git_add_paths`: one `sparse-checkout add` run.
    fn add_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        git_add_paths(self.policy, dir, paths)
    }

    /// `git_remove_working_copy`: one `worktree remove` run, `--force` only when even with changes.
    fn remove_working_copy(&self, dir: &Path, copy: &Path, even_with_changes: bool) -> Result<(), VcsError> {
        git_remove_working_copy(self.policy, dir, copy, even_with_changes)
    }

    /// `git_sparse_off`: rev-parse --git-path index, the fill with no index file, else the whole-copy check (the
    /// sparse setting, then `git_is_sparse`), then `sparse-checkout disable` unless the copy is whole.
    fn sparse_off(&self, dir: &Path) -> Result<(), VcsError> {
        git_sparse_off(self.policy, dir)
    }

    /// `git_fetch_ref`: one forced `fetch` of one refspec, writing no other ref; the network write with no time limit.
    fn fetch_ref(&self, dir: &Path, remote: &str, remote_ref: &str, local_ref: &str) -> Result<FetchOutcome, VcsError> {
        git_fetch_ref(self.policy, dir, remote, remote_ref, local_ref)
    }

    fn push_refs(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        git_push_refs(self.policy, dir, remote, pushes, label, false).map(|report| report.outcomes)
    }

    fn push_refs_atomic(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        git_push_refs(self.policy, dir, remote, pushes, label, true).map(|report| report.outcomes)
    }

    fn push_refs_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        git_push_refs(self.policy, dir, remote, pushes, label, false)
    }

    fn push_refs_atomic_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        git_push_refs(self.policy, dir, remote, pushes, label, true)
    }

    /// `git_pack_store`: one `maintenance run --task=gc` with no time limit.
    fn pack_store(&self, dir: &Path) -> Result<(), VcsError> {
        git_pack_store(self.policy, dir)
    }

    /// `git_files_as_tree`: the copy's files from its top, excludes left out, as a tree on a temp index from `base`.
    fn files_as_tree(&self, dir: &Path, base: &Revision, excludes: &[Exclude]) -> Result<Revision, VcsError> {
        git_files_as_tree(self.policy, dir, base, excludes)
    }

    /// `git_index_as_tree`: the index as a tree, written from a copy of it, or its unmerged paths.
    fn index_as_tree(&self, dir: &Path) -> Result<IndexTreeOutcome, VcsError> {
        git_index_as_tree(self.policy, dir)
    }

    /// `git_tree_with_paths`: `base`'s tree with paths taken from `from`, written on a temporary index.
    fn tree_with_paths(
        &self,
        dir: &Path,
        base: &Revision,
        from: &Revision,
        paths: &[String],
    ) -> Result<TreeWithPathsOutcome, VcsError> {
        git_tree_with_paths(self.policy, dir, base, from, paths)
    }

    /// `git_tree_of_entries`: a tree of the given entries, written on a fresh temporary index.
    fn tree_of_entries(&self, dir: &Path, entries: &[TreeEntryAt]) -> Result<Revision, VcsError> {
        git_tree_of_entries(self.policy, dir, entries)
    }

    /// `git_move_working_copy`: two tree checks, a refresh, a dry-run check and `read-tree -m -u`; when git refuses,
    /// three reads list every path in the way.
    fn move_working_copy(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<MoveOutcome, VcsError> {
        git_move_working_copy(self.policy, dir, from, to)
    }

    /// `git_message_with_trailers`: trailers added in an empty temporary folder with no configuration file.
    fn message_with_trailers(
        &self,
        _dir: &Path,
        message: &str,
        trailers: &[(String, String)],
    ) -> Result<String, VcsError> {
        git_message_with_trailers(self.policy, message, trailers)
    }

    /// `git_set_index`: the tree check, `read-tree --reset`, the sparse setting read and, on a partial copy, the
    /// skip-worktree marks on entries outside the cone whose files are absent from disk.
    fn set_index(&self, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
        git_set_index(self.policy, dir, tree)
    }

    /// `git_write_paths_from`: the tree check, one `ls-tree` that refuses a path `tree` lacks, the prefetch of the
    /// paths' blobs a partial clone lacks, found with lazy fetch off (`prefetch_missing_blobs`), then one
    /// `restore --overlay` of the named paths from `tree`.
    fn write_paths_from(&self, dir: &Path, tree: &Revision, paths: &[String]) -> Result<(), VcsError> {
        git_write_paths_from(self.policy, dir, tree, paths)
    }

    /// `git_fill_working_copy`: `read-tree --reset --no-sparse-checkout HEAD`, then
    /// `checkout-index -a -f -u --ignore-skip-worktree-bits`.
    fn fill_working_copy(&self, dir: &Path) -> Result<(), VcsError> {
        git_fill_working_copy(self.policy, dir)
    }

    /// `git_system_version`: one bounded `git version`, read against the write floor 2.46.0.
    fn system_version(&self, dir: &Path) -> Result<SystemVersion, VcsError> {
        git_system_version(self.policy, dir)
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
        git_commit_with_hooks(self.policy, dir, tree, parents, message, author.as_ref(), committer.as_ref())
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
        git_commit_with_hooks_signed_if_configured(self.policy, dir, tree, parents, message, author, committer)
    }

    /// `git_index_entries`: one bounded `ls-files -s -z --full-name -- :/`; answers Jin's runners.
    fn index_entries(&self, dir: &Path) -> Result<Vec<IndexEntry>, VcsError> {
        git_index_entries(self.policy, dir)
    }

    /// `git_commit_signature`: a bounded cat-file --batch of the commit, then a bounded log read; answers Tao's
    /// approvals by signature.
    fn commit_signature(&self, dir: &Path, commit: &Revision) -> Result<CommitSignature, VcsError> {
        git_commit_signature(self.policy, dir, commit)
    }

    /// `git_is_sparse`: the index file read directly, or one bounded `ls-files -t -z -- :/`; answers Tessera's Done 9.
    fn is_sparse(&self, dir: &Path) -> Result<bool, VcsError> {
        git_is_sparse(self.policy, dir)
    }

    /// `git_tracks_path`: one bounded `ls-files -z --cached` of the literal path; answers Tessera's Done 9.
    fn tracks_path(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        git_tracks_path(self.policy, dir, path)
    }

    /// `git_ignore_rule_files_by_role`: the exclude files from the git dir's files, then one bounded
    /// `config --get core.excludesFile`; answers Tessera's Done 9.
    fn ignore_rule_files_by_role(&self, dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        git_ignore_rule_files_by_role(self.policy, dir)
    }

    /// `git_worktree_link`: the `.git` entry and the files it names, no git run; answers Tessera's Done 9.
    fn worktree_link(&self, dir: &Path) -> Result<WorktreeLink, VcsError> {
        git_worktree_link(dir)
    }

    /// `git_folder_ignored_files`: the folder's own `.gitignore` files, no git run; answers Jin's ccjin.
    fn folder_ignored_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_folder_ignored_files(dir)
    }

    /// `git_folder_ignored_folders`: the folder's own `.gitignore` files, no git run; answers Jin.
    fn folder_ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_folder_ignored_folders(dir)
    }

    /// `git_sparse_leaves_out`: the git dir's `info/sparse-checkout`, no git run; answers Jin's ccjin.
    fn sparse_leaves_out(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        git_sparse_leaves_out(dir, path)
    }

    /// `git_head_watch_paths`: HEAD, the ref's loose file or folder and packed-refs, or the reftable stacks'
    /// `tables.list`,
    /// from the files; no git run; answers Tessera's Done 9.
    fn head_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_head_watch_paths(dir)
    }

    /// `git_file_kind_settings`: one bounded `git config --get-regexp` for `core.fileMode` and `core.symlinks`, git's
    /// defaults where unset; answers Jin.
    fn file_kind_settings(&self, dir: &Path) -> Result<FileKindSettings, VcsError> {
        git_file_kind_settings(self.policy, dir)
    }

    /// `git_config_origin`: one bounded `git config --show-scope --show-origin -z --get` for `key`, its origin made
    /// absolute by one more bounded `rev-parse --show-toplevel` where git printed it relative; answers Wuji.
    fn config_origin(&self, dir: &Path, key: &str) -> Result<Option<ConfigSetting>, VcsError> {
        git_config_origin(self.policy, dir, key)
    }

    /// `git_uncommitted_diff_as_stored`: question 21's runs with `core.fileMode` as `dir`'s configuration sets it and
    /// the objects read as stored; answers Jin.
    fn uncommitted_diff_as_stored(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        git_uncommitted_diff_as_stored(self.policy, dir)
    }
}
