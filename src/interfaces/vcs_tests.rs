// codechi:test zut
use crate::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

struct UnsupportedVcs;

impl Vcs for UnsupportedVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { unimplemented!() }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

#[test]
fn own_repository_variants_are_copyable_comparable_and_debuggable() {
    let embedded = OwnRepository::Embedded;
    let copied = embedded;
    assert_eq!(copied, embedded.clone());
    assert_ne!(OwnRepository::None, OwnRepository::Embedded);
    assert_ne!(OwnRepository::OtherWorkingCopy, OwnRepository::Embedded);
    assert_ne!(OwnRepository::None, OwnRepository::OtherWorkingCopy);
    assert_eq!(format!("{embedded:?}"), "Embedded");
}

mod capability_union {
    use super::UnsupportedVcs;
    use crate::{Expected, Listing, PushCheck, RefMove, RefPush, Revision, SeriesRange, VcsError};
    use crate::{VcsHooks, VcsReads, VcsRemotes, VcsWorkingCopies, VcsWrites};
    use std::path::Path;

    // `Vcs` is not in scope: each call below resolves only if exactly one capability trait declares the method
    // (none: no method found; two: ambiguous), so this compiling proves each method named below is in exactly one
    // capability; a new `Vcs` method goes in this list, in tests/vcs/git_vcs_capability_answers.rs, as a forward in
    // src/git_vcs_under_vcs.rs and in its trait's `NoCapability` test (src/vcs_<trait>_tests.rs).
    #[test]
    fn every_vcs_method_is_in_exactly_one_capability() {
        let (u, dir, id) = (UnsupportedVcs, Path::new("/any"), Revision("a".repeat(40)));
        let range = || SeriesRange { base: id.clone(), tip: id.clone() };
        let paths = ["d".to_string()];
        let moves = [RefMove { name: "refs/heads/main".into(), expected: Expected::MustNotExist, new: Some(id.clone()) }];
        let pushes =
            [RefPush { local: Some(id.clone()), remote_ref: "refs/heads/main".into(), check: PushCheck::MustNotExist }];
        // The 13 methods `Vcs` requires: UnsupportedVcs leaves them unimplemented, so they are only compiled.
        let _required = || {
            let _ = (u.revision(dir), u.changed_between(dir, &id, &id), u.dirty_paths(dir), u.files(dir));
            let _ = (u.is_ignored(dir, dir), u.ignored_folders(dir), u.ignore_rule_files(dir));
            let _ = (u.nested_repositories(dir), u.untracked_folders(dir), u.shared_store(dir));
            let _ = (u.sibling_working_copies(dir), u.working_copy_root(dir), u.revision_distance(dir, &id, &id));
        };
        let defaulted = [
            ("resolve_revision", u.resolve_revision(dir, "HEAD").err()),
            ("changes", u.changes(dir, &crate::ChangesSince::LastRevision).err()),
            ("tracked_changes", u.tracked_changes(dir).err()),
            ("own_repository", u.own_repository(dir).err()),
            ("common_ancestor", u.common_ancestor(dir, "main").err()),
            ("mid_rewrite", u.mid_rewrite(dir).err()),
            ("uncommitted_paths", u.uncommitted_paths(dir).err()),
            ("file_at_revision", u.file_at_revision(dir, &id, "f").err()),
            ("files_at_revision", u.files_at_revision(dir, &id).err()),
            ("stored_contents", u.stored_contents(dir, &[]).err()),
            ("stored_contents_up_to", u.stored_contents_up_to(dir, &[], 10).err()),
            ("stored_file_size", u.stored_file_size(dir, &id, Path::new("f")).err()),
            ("tracked_entries", u.tracked_entries(dir).err()),
            ("file_bytes_at_revision", u.file_bytes_at_revision(dir, &id, "f").err()),
            ("added_lines", u.added_lines(dir, &id, &[]).err()),
            ("nested_repository_pins", u.nested_repository_pins(dir).err()),
            ("uncommitted_diff", u.uncommitted_diff(dir).err()),
            ("untracked_entries", u.untracked_entries(dir).err()),
            ("working_tree_diff", u.working_tree_diff(dir, &id).err()),
            ("ref_value", u.ref_value(dir, "refs/heads/main").err()),
            ("refs_under", u.refs_under(dir, "refs/").err()),
            ("is_valid_ref_name", u.is_valid_ref_name(dir, "refs/heads/main").err()),
            ("own_store", u.own_store(dir).err()),
            ("checked_out", u.checked_out(dir).err()),
            ("working_copy_changes", u.working_copy_changes(dir).err()),
            ("partial_paths", u.partial_paths(dir).err()),
            ("commit_details", u.commit_details(dir, &id).err()),
            ("commits_between", u.commits_between(dir, &id, &id).err()),
            ("first_parent_line", u.first_parent_line(dir, &id, &id).err()),
            ("merge_base", u.merge_base(dir, &id, &id).err()),
            ("is_ancestor", u.is_ancestor(dir, &id, &id).err()),
            ("change_identity", u.change_identity(dir, &id).err()),
            ("series_comparison", u.series_comparison(dir, range(), range()).err()),
            ("tree_entry", u.tree_entry(dir, &id, Path::new("f")).err()),
            ("message_trailers", u.message_trailers(dir, "m").err()),
            ("bytes_only_reached_by", u.bytes_only_reached_by(dir, &[]).err()),
            ("listing_size", u.listing_size(dir, Listing::Status).err()),
            ("can_replay", u.can_replay(dir).err()),
            ("message_with_trailers", u.message_with_trailers(dir, "m", &[]).err()),
            ("system_version", u.system_version(dir).err()),
            ("index_entries", u.index_entries(dir).err()),
            ("commit_signature", u.commit_signature(dir, &id).err()),
            ("is_sparse", u.is_sparse(dir).err()),
            ("tracks_path", u.tracks_path(dir, "f").err()),
            ("folder_ignored_files", u.folder_ignored_files(dir).err()),
            ("folder_ignored_folders", u.folder_ignored_folders(dir).err()),
            ("sparse_leaves_out", u.sparse_leaves_out(dir, "f").err()),
            ("ignore_rule_files_by_role", u.ignore_rule_files_by_role(dir).err()),
            ("worktree_link", u.worktree_link(dir).err()),
            ("head_watch_paths", u.head_watch_paths(dir).err()),
            ("lineage", u.lineage(dir).err()),
            ("lineage_along", u.lineage_along(dir, &[]).err()),
            ("lineage_watch_paths", u.lineage_watch_paths(dir).err()),
            ("file_kind_settings", u.file_kind_settings(dir).err()),
            ("sparse_patterns", u.sparse_patterns(dir).err()),
            ("sparse_watch_paths", u.sparse_watch_paths(dir).err()),
            ("config_origin", u.config_origin(dir, "a.b").err()),
            ("uncommitted_diff_as_stored", u.uncommitted_diff_as_stored(dir).err()),
            ("record_nested_repository", u.record_nested_repository(dir, "p", &id).err()),
            ("track_paths_with_kinds", u.track_paths_with_kinds(dir, &[]).err()),
            ("stage_all", u.stage_all(dir).err()),
            ("commit_index", u.commit_index(dir, "n", "e", "m").err()),
            ("move_refs", u.move_refs(dir, &moves, None).err()),
            ("put_on_branch", u.put_on_branch(dir, "refs/heads/main", None).err()),
            ("commit_tree", u.commit_tree(dir, &id, &[], "m", None, None).err()),
            ("commit_tree_signed_if_configured", u.commit_tree_signed_if_configured(dir, &id, &[], "m", None, None).err()),
            ("merge_trees", u.merge_trees(dir, &id, &id, None, &id).err()),
            ("replay_onto", u.replay_onto(dir, &id, "refs/heads/main", &id, &id).err()),
            ("files_as_tree", u.files_as_tree(dir, &id, &[]).err()),
            ("index_as_tree", u.index_as_tree(dir).err()),
            ("tree_with_paths", u.tree_with_paths(dir, &id, &id, &[]).err()),
            ("pack_store", u.pack_store(dir).err()),
            ("write_blob", u.write_blob(dir, b"x").err()),
            ("tree_of_entries", u.tree_of_entries(dir, &[]).err()),
            ("make_working_copy_at", u.make_working_copy_at(dir, &id, Path::new("/any/copy")).err()),
            ("make_repository", u.make_repository(dir).err()),
            ("copy_repository_at", u.copy_repository_at(dir, &id, Path::new("/any/copy")).err()),
            ("set_index", u.set_index(dir, &id).err()),
            ("move_working_copy", u.move_working_copy(dir, &id, &id).err()),
            ("write_paths_from", u.write_paths_from(dir, &id, &paths).err()),
            ("make_empty_working_copy", u.make_empty_working_copy(dir, Path::new("/any/copy"), &id, None).err()),
            ("fill_working_copy", u.fill_working_copy(dir).err()),
            ("choose_paths", u.choose_paths(dir, &paths).err()),
            ("add_paths", u.add_paths(dir, &paths).err()),
            ("remove_working_copy", u.remove_working_copy(dir, Path::new("/any/copy"), false).err()),
            ("sparse_off", u.sparse_off(dir).err()),
            ("remote_refs", u.remote_refs(dir, "origin", &[]).err()),
            ("remote_push_urls", u.remote_push_urls(dir, "origin").err()),
            ("fetch_ref", u.fetch_ref(dir, "origin", "refs/heads/a", "refs/heads/b").err()),
            ("push_refs", u.push_refs(dir, "origin", &pushes, None).err()),
            ("push_refs_atomic", u.push_refs_atomic(dir, "origin", &pushes, None).err()),
            ("push_refs_with_messages", u.push_refs_with_messages(dir, "origin", &pushes, None).err()),
            ("push_refs_atomic_with_messages", u.push_refs_atomic_with_messages(dir, "origin", &pushes, None).err()),
            ("hooks_folder", u.hooks_folder(dir).err()),
            ("commit_with_hooks", u.commit_with_hooks(dir, &id, &[], "m", None, None).err()),
            (
                "commit_with_hooks_signed_if_configured",
                u.commit_with_hooks_signed_if_configured(dir, &id, &[], "m", None, None).err(),
            ),
        ];
        for (method, error) in defaulted {
            assert_eq!(error, Some(VcsError::Unavailable), "{method}");
        }
    }
}
