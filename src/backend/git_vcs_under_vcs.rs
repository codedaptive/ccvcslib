//! `GitVcsUnder`'s `Vcs` impl: each question `GitVcs`'s own, run under the control by `GitVcsUnder::run`.
//! Past the charter's 150 lines because it is one impl of one trait, each method one line of forwarding. Every method
//! is written out, none left to the trait's default, and each calls `GitVcs`'s impl by its full path.

use crate::Lineage;
use crate::{AddedLines, ChangedPath, Changes, ChangesSince, CheckedOut, CommitDetails, CommitSignature, Exclude};
use crate::{FetchOutcome, HookedCommit, HooksFolder, IndexEntry, IndexTreeOutcome, Listing, MergeOutcome};
use crate::{MoveOutcome, MoveRefsOutcome, NestedPin, OperationLabel, OwnRepository, Person, PushOutcome, PushReport, RefMove};
use crate::{RefPush, RefValue, ReplayOutcome, Revision, RevisionEntry, RevisionEntryKind, SeriesRange};
use crate::{SiblingWorkingCopy, SystemVersion, TrackedEntry, TreeEntry, TreeEntryAt, TreeWithPathsOutcome};
use crate::{GitVcsUnder, UncommittedPath, Vcs, VcsError, WorkingCopyChanges, WorkingCopyFiles};
use crate::{ConfigSetting, FileKindSettings, IgnoreRuleFile, SignedCommitOutcome, SignedHookedCommit, SparsePatterns, WorktreeLink};
use std::path::{Path, PathBuf};

impl Vcs for GitVcsUnder {
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        self.run(|vcs| Vcs::revision(vcs, dir))
    }

    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        self.run(|vcs| Vcs::tracked_entries(vcs, dir))
    }

    fn make_working_copy_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::make_working_copy_at(vcs, dir, revision, into))
    }

    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        self.run(|vcs| Vcs::resolve_revision(vcs, dir, name))
    }

    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        self.run(|vcs| Vcs::changed_between(vcs, dir, from, to))
    }

    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        self.run(|vcs| Vcs::changes(vcs, dir, since))
    }

    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.run(|vcs| Vcs::dirty_paths(vcs, dir))
    }

    fn tracked_changes(&self, dir: &Path) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::tracked_changes(vcs, dir))
    }

    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        self.run(|vcs| Vcs::files(vcs, dir))
    }

    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::is_ignored(vcs, dir, path))
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::ignored_folders(vcs, dir))
    }

    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::ignore_rule_files(vcs, dir))
    }

    fn nested_repositories(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::nested_repositories(vcs, dir))
    }

    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        self.run(|vcs| Vcs::own_repository(vcs, dir))
    }

    fn untracked_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::untracked_folders(vcs, dir))
    }

    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.run(|vcs| Vcs::shared_store(vcs, dir))
    }

    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        self.run(|vcs| Vcs::sibling_working_copies(vcs, dir))
    }

    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.run(|vcs| Vcs::working_copy_root(vcs, dir))
    }

    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        self.run(|vcs| Vcs::revision_distance(vcs, dir, a, b))
    }

    fn common_ancestor(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        self.run(|vcs| Vcs::common_ancestor(vcs, dir, name))
    }

    fn mid_rewrite(&self, dir: &Path) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::mid_rewrite(vcs, dir))
    }

    fn uncommitted_paths(&self, dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        self.run(|vcs| Vcs::uncommitted_paths(vcs, dir))
    }

    fn files_at_revision(&self, dir: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        self.run(|vcs| Vcs::files_at_revision(vcs, dir, revision))
    }

    fn stored_contents(&self, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        self.run(|vcs| Vcs::stored_contents(vcs, dir, ids))
    }

    fn stored_contents_up_to(&self, dir: &Path, ids: &[String], max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        self.run(|vcs| Vcs::stored_contents_up_to(vcs, dir, ids, max_bytes))
    }

    fn stored_file_size(&self, dir: &Path, revision: &Revision, path: &Path) -> Result<Option<u64>, VcsError> {
        self.run(|vcs| Vcs::stored_file_size(vcs, dir, revision, path))
    }

    fn file_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<String>, VcsError> {
        self.run(|vcs| Vcs::file_at_revision(vcs, dir, revision, path))
    }

    fn file_bytes_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        self.run(|vcs| Vcs::file_bytes_at_revision(vcs, dir, revision, path))
    }

    fn added_lines(&self, dir: &Path, base: &Revision, paths: &[String]) -> Result<Vec<AddedLines>, VcsError> {
        self.run(|vcs| Vcs::added_lines(vcs, dir, base, paths))
    }

    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
        self.run(|vcs| Vcs::nested_repository_pins(vcs, dir))
    }

    fn uncommitted_diff(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        self.run(|vcs| Vcs::uncommitted_diff(vcs, dir))
    }

    fn make_repository(&self, dir: &Path) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::make_repository(vcs, dir))
    }

    fn record_nested_repository(&self, dir: &Path, path: &str, revision: &Revision) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::record_nested_repository(vcs, dir, path, revision))
    }

    fn track_paths_with_kinds(&self, dir: &Path, paths: &[(String, RevisionEntryKind)]) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::track_paths_with_kinds(vcs, dir, paths))
    }

    fn copy_repository_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::copy_repository_at(vcs, dir, revision, into))
    }

    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::untracked_entries(vcs, dir))
    }

    fn working_tree_diff(&self, dir: &Path, base: &Revision) -> Result<Vec<u8>, VcsError> {
        self.run(|vcs| Vcs::working_tree_diff(vcs, dir, base))
    }

    fn stage_all(&self, dir: &Path) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::stage_all(vcs, dir))
    }

    fn commit_index(&self, dir: &Path, name: &str, email: &str, message: &str) -> Result<Revision, VcsError> {
        self.run(|vcs| Vcs::commit_index(vcs, dir, name, email, message))
    }

    fn ref_value(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        self.run(|vcs| Vcs::ref_value(vcs, dir, name))
    }

    fn refs_under(&self, dir: &Path, prefix: &str) -> Result<Vec<RefValue>, VcsError> {
        self.run(|vcs| Vcs::refs_under(vcs, dir, prefix))
    }

    fn is_valid_ref_name(&self, dir: &Path, name: &str) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::is_valid_ref_name(vcs, dir, name))
    }

    fn own_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.run(|vcs| Vcs::own_store(vcs, dir))
    }

    fn checked_out(&self, dir: &Path) -> Result<CheckedOut, VcsError> {
        self.run(|vcs| Vcs::checked_out(vcs, dir))
    }

    fn working_copy_changes(&self, dir: &Path) -> Result<WorkingCopyChanges, VcsError> {
        self.run(|vcs| Vcs::working_copy_changes(vcs, dir))
    }

    fn partial_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::partial_paths(vcs, dir))
    }

    fn commit_details(&self, dir: &Path, commit: &Revision) -> Result<CommitDetails, VcsError> {
        self.run(|vcs| Vcs::commit_details(vcs, dir, commit))
    }

    fn commits_between(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        self.run(|vcs| Vcs::commits_between(vcs, dir, base, tip))
    }

    fn first_parent_line(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        self.run(|vcs| Vcs::first_parent_line(vcs, dir, base, tip))
    }

    fn merge_base(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<Option<Revision>, VcsError> {
        self.run(|vcs| Vcs::merge_base(vcs, dir, a, b))
    }

    fn is_ancestor(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::is_ancestor(vcs, dir, a, b))
    }

    fn change_identity(&self, dir: &Path, commit: &Revision) -> Result<Option<String>, VcsError> {
        self.run(|vcs| Vcs::change_identity(vcs, dir, commit))
    }

    fn series_comparison(&self, dir: &Path, old: SeriesRange, new: SeriesRange) -> Result<String, VcsError> {
        self.run(|vcs| Vcs::series_comparison(vcs, dir, old, new))
    }

    fn tree_entry(&self, dir: &Path, tree: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        self.run(|vcs| Vcs::tree_entry(vcs, dir, tree, path))
    }

    fn hooks_folder(&self, dir: &Path) -> Result<HooksFolder, VcsError> {
        self.run(|vcs| Vcs::hooks_folder(vcs, dir))
    }

    fn message_trailers(&self, dir: &Path, message: &str) -> Result<Vec<(String, String)>, VcsError> {
        self.run(|vcs| Vcs::message_trailers(vcs, dir, message))
    }

    fn remote_refs(&self, dir: &Path, remote: &str, patterns: &[String]) -> Result<Vec<RefValue>, VcsError> {
        self.run(|vcs| Vcs::remote_refs(vcs, dir, remote, patterns))
    }

    fn remote_push_urls(&self, dir: &Path, remote: &str) -> Result<Vec<String>, VcsError> {
        self.run(|vcs| Vcs::remote_push_urls(vcs, dir, remote))
    }

    fn bytes_only_reached_by(&self, dir: &Path, refs: &[String]) -> Result<u64, VcsError> {
        self.run(|vcs| Vcs::bytes_only_reached_by(vcs, dir, refs))
    }

    fn listing_size(&self, dir: &Path, listing: Listing) -> Result<u64, VcsError> {
        self.run(|vcs| Vcs::listing_size(vcs, dir, listing))
    }

    fn move_refs(
        &self,
        dir: &Path,
        moves: &[RefMove],
        label: Option<&OperationLabel>,
    ) -> Result<MoveRefsOutcome, VcsError> {
        self.run(|vcs| Vcs::move_refs(vcs, dir, moves, label))
    }

    fn put_on_branch(&self, dir: &Path, branch: &str, label: Option<&OperationLabel>) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::put_on_branch(vcs, dir, branch, label))
    }

    fn commit_tree(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<Revision, VcsError> {
        self.run(|vcs| Vcs::commit_tree(vcs, dir, tree, parents, message, author, committer))
    }

    fn commit_tree_signed_if_configured(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<SignedCommitOutcome, VcsError> {
        self.run(|vcs| Vcs::commit_tree_signed_if_configured(vcs, dir, tree, parents, message, author, committer))
    }

    fn write_blob(&self, dir: &Path, bytes: &[u8]) -> Result<Revision, VcsError> {
        self.run(|vcs| Vcs::write_blob(vcs, dir, bytes))
    }

    fn merge_trees(
        &self,
        dir: &Path,
        ours: &Revision,
        theirs: &Revision,
        base: Option<Revision>,
        attributes_from: &Revision,
    ) -> Result<MergeOutcome, VcsError> {
        self.run(|vcs| Vcs::merge_trees(vcs, dir, ours, theirs, base, attributes_from))
    }

    fn replay_onto(
        &self,
        dir: &Path,
        base: &Revision,
        tip_ref: &str,
        onto: &Revision,
        attributes_from: &Revision,
    ) -> Result<ReplayOutcome, VcsError> {
        self.run(|vcs| Vcs::replay_onto(vcs, dir, base, tip_ref, onto, attributes_from))
    }

    fn can_replay(&self, dir: &Path) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::can_replay(vcs, dir))
    }

    fn make_empty_working_copy(
        &self,
        dir: &Path,
        into: &Path,
        revision: &Revision,
        branch: Option<&str>,
    ) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::make_empty_working_copy(vcs, dir, into, revision, branch))
    }

    fn choose_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::choose_paths(vcs, dir, paths))
    }

    fn add_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::add_paths(vcs, dir, paths))
    }

    fn remove_working_copy(&self, dir: &Path, copy: &Path, even_with_changes: bool) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::remove_working_copy(vcs, dir, copy, even_with_changes))
    }

    fn sparse_off(&self, dir: &Path) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::sparse_off(vcs, dir))
    }

    fn fetch_ref(&self, dir: &Path, remote: &str, remote_ref: &str, local_ref: &str) -> Result<FetchOutcome, VcsError> {
        self.run(|vcs| Vcs::fetch_ref(vcs, dir, remote, remote_ref, local_ref))
    }

    fn push_refs(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        self.run(|vcs| Vcs::push_refs(vcs, dir, remote, pushes, label))
    }

    fn push_refs_atomic(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        self.run(|vcs| Vcs::push_refs_atomic(vcs, dir, remote, pushes, label))
    }

    fn push_refs_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        self.run(|vcs| Vcs::push_refs_with_messages(vcs, dir, remote, pushes, label))
    }

    fn push_refs_atomic_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        self.run(|vcs| Vcs::push_refs_atomic_with_messages(vcs, dir, remote, pushes, label))
    }

    fn pack_store(&self, dir: &Path) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::pack_store(vcs, dir))
    }

    fn files_as_tree(&self, dir: &Path, base: &Revision, excludes: &[Exclude]) -> Result<Revision, VcsError> {
        self.run(|vcs| Vcs::files_as_tree(vcs, dir, base, excludes))
    }

    fn index_as_tree(&self, dir: &Path) -> Result<IndexTreeOutcome, VcsError> {
        self.run(|vcs| Vcs::index_as_tree(vcs, dir))
    }

    fn tree_with_paths(
        &self,
        dir: &Path,
        base: &Revision,
        from: &Revision,
        paths: &[String],
    ) -> Result<TreeWithPathsOutcome, VcsError> {
        self.run(|vcs| Vcs::tree_with_paths(vcs, dir, base, from, paths))
    }

    fn tree_of_entries(&self, dir: &Path, entries: &[TreeEntryAt]) -> Result<Revision, VcsError> {
        self.run(|vcs| Vcs::tree_of_entries(vcs, dir, entries))
    }

    fn move_working_copy(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<MoveOutcome, VcsError> {
        self.run(|vcs| Vcs::move_working_copy(vcs, dir, from, to))
    }

    fn message_with_trailers(
        &self,
        dir: &Path,
        message: &str,
        trailers: &[(String, String)],
    ) -> Result<String, VcsError> {
        self.run(|vcs| Vcs::message_with_trailers(vcs, dir, message, trailers))
    }

    fn set_index(&self, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::set_index(vcs, dir, tree))
    }

    fn write_paths_from(&self, dir: &Path, tree: &Revision, paths: &[String]) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::write_paths_from(vcs, dir, tree, paths))
    }

    fn fill_working_copy(&self, dir: &Path) -> Result<(), VcsError> {
        self.run(|vcs| Vcs::fill_working_copy(vcs, dir))
    }

    fn system_version(&self, dir: &Path) -> Result<SystemVersion, VcsError> {
        self.run(|vcs| Vcs::system_version(vcs, dir))
    }

    fn commit_with_hooks(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<HookedCommit, VcsError> {
        self.run(|vcs| Vcs::commit_with_hooks(vcs, dir, tree, parents, message, author, committer))
    }

    fn commit_with_hooks_signed_if_configured(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<SignedHookedCommit, VcsError> {
        self.run(|vcs| Vcs::commit_with_hooks_signed_if_configured(vcs, dir, tree, parents, message, author, committer))
    }

    fn index_entries(&self, dir: &Path) -> Result<Vec<IndexEntry>, VcsError> {
        self.run(|vcs| Vcs::index_entries(vcs, dir))
    }

    fn commit_signature(&self, dir: &Path, commit: &Revision) -> Result<CommitSignature, VcsError> {
        self.run(|vcs| Vcs::commit_signature(vcs, dir, commit))
    }

    fn is_sparse(&self, dir: &Path) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::is_sparse(vcs, dir))
    }

    fn tracks_path(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::tracks_path(vcs, dir, path))
    }

    fn ignore_rule_files_by_role(&self, dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        self.run(|vcs| Vcs::ignore_rule_files_by_role(vcs, dir))
    }

    fn worktree_link(&self, dir: &Path) -> Result<WorktreeLink, VcsError> {
        self.run(|vcs| Vcs::worktree_link(vcs, dir))
    }

    fn folder_ignored_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::folder_ignored_files(vcs, dir))
    }

    fn folder_ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::folder_ignored_folders(vcs, dir))
    }

    fn sparse_leaves_out(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        self.run(|vcs| Vcs::sparse_leaves_out(vcs, dir, path))
    }

    fn head_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::head_watch_paths(vcs, dir))
    }

    fn file_kind_settings(&self, dir: &Path) -> Result<FileKindSettings, VcsError> {
        self.run(|vcs| Vcs::file_kind_settings(vcs, dir))
    }

    fn sparse_patterns(&self, dir: &Path) -> Result<SparsePatterns, VcsError> {
        self.run(|vcs| Vcs::sparse_patterns(vcs, dir))
    }

    fn config_origin(&self, dir: &Path, key: &str) -> Result<Option<ConfigSetting>, VcsError> {
        self.run(|vcs| Vcs::config_origin(vcs, dir, key))
    }

    fn uncommitted_diff_as_stored(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        self.run(|vcs| Vcs::uncommitted_diff_as_stored(vcs, dir))
    }

    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        self.run(|vcs| Vcs::lineage(vcs, dir))
    }

    fn lineage_along(&self, dir: &Path, above: &[&str]) -> Result<Lineage, VcsError> {
        self.run(|vcs| Vcs::lineage_along(vcs, dir, above))
    }

    fn lineage_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::lineage_watch_paths(vcs, dir))
    }

    fn sparse_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.run(|vcs| Vcs::sparse_watch_paths(vcs, dir))
    }
}
