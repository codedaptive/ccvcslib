use crate::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

struct UnsupportedVcs;

impl Vcs for UnsupportedVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { unimplemented!() }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

#[test]
fn file_at_revision_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.file_at_revision(Path::new("/any"), &Revision("abcd".into()), "file.txt"), Err(VcsError::Unavailable));
}

#[test]
fn unit_a_resolve_revision_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.resolve_revision(Path::new("/any"), "HEAD"), Err(VcsError::Unavailable));
}

#[test]
fn unit_a_common_ancestor_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.common_ancestor(Path::new("/any"), "main"), Err(VcsError::Unavailable));
}

#[test]
fn unit_a_changes_defaults_to_unavailable() {
    assert_eq!(
        UnsupportedVcs.changes(Path::new("/any"), &crate::ChangesSince::LastRevision),
        Err(VcsError::Unavailable)
    );
}

#[test]
fn unit_a_tracked_changes_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.tracked_changes(Path::new("/any")), Err(VcsError::Unavailable));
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

#[test]
fn uncommitted_paths_defaults_to_unavailable() {
    let answer: Result<Vec<crate::UncommittedPath>, VcsError> = UnsupportedVcs.uncommitted_paths(Path::new("/any"));
    assert_eq!(answer, Err(VcsError::Unavailable));
}

#[test]
fn mid_rewrite_defaults_to_unavailable() {
    let answer: Result<bool, VcsError> = UnsupportedVcs.mid_rewrite(Path::new("/any"));
    assert_eq!(answer, Err(VcsError::Unavailable));
}

#[test]
fn ref_and_remote_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    assert_eq!(UnsupportedVcs.ref_value(dir, "refs/heads/main"), Err(VcsError::Unavailable), "ref_value");
    assert_eq!(UnsupportedVcs.refs_under(dir, "refs/"), Err(VcsError::Unavailable), "refs_under");
    assert_eq!(UnsupportedVcs.is_valid_ref_name(dir, "refs/heads/main"), Err(VcsError::Unavailable), "is_valid_ref_name");
    assert_eq!(UnsupportedVcs.remote_refs(dir, "origin", &[]), Err(VcsError::Unavailable), "remote_refs");
    assert_eq!(UnsupportedVcs.remote_push_urls(dir, "origin"), Err(VcsError::Unavailable), "remote_push_urls");
}

#[test]
fn own_repository_defaults_to_unavailable() {
    let answer: Result<OwnRepository, VcsError> = UnsupportedVcs.own_repository(Path::new("/any"));
    assert_eq!(answer, Err(VcsError::Unavailable));
}

#[test]
fn working_copy_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    assert_eq!(UnsupportedVcs.own_store(dir), Err(VcsError::Unavailable), "own_store");
    assert_eq!(UnsupportedVcs.checked_out(dir), Err(VcsError::Unavailable), "checked_out");
    assert_eq!(UnsupportedVcs.working_copy_changes(dir), Err(VcsError::Unavailable), "working_copy_changes");
    assert_eq!(UnsupportedVcs.partial_paths(dir), Err(VcsError::Unavailable), "partial_paths");
}

#[test]
fn commit_and_history_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    let id = Revision("a".repeat(40));
    let range = || crate::SeriesRange { base: id.clone(), tip: id.clone() };
    assert_eq!(UnsupportedVcs.commit_details(dir, &id), Err(VcsError::Unavailable), "commit_details");
    assert_eq!(UnsupportedVcs.commits_between(dir, &id, &id), Err(VcsError::Unavailable), "commits_between");
    assert_eq!(UnsupportedVcs.first_parent_line(dir, &id, &id), Err(VcsError::Unavailable), "first_parent_line");
    assert_eq!(UnsupportedVcs.merge_base(dir, &id, &id), Err(VcsError::Unavailable), "merge_base");
    assert_eq!(UnsupportedVcs.is_ancestor(dir, &id, &id), Err(VcsError::Unavailable), "is_ancestor");
    assert_eq!(UnsupportedVcs.change_identity(dir, &id), Err(VcsError::Unavailable), "change_identity");
    assert_eq!(UnsupportedVcs.series_comparison(dir, range(), range()), Err(VcsError::Unavailable), "series_comparison");
}

#[test]
fn tree_hooks_trailer_and_size_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    let id = Revision("a".repeat(40));
    assert_eq!(UnsupportedVcs.tree_entry(dir, &id, Path::new("file")), Err(VcsError::Unavailable), "tree_entry");
    assert_eq!(UnsupportedVcs.hooks_folder(dir), Err(VcsError::Unavailable), "hooks_folder");
    assert_eq!(UnsupportedVcs.message_trailers(dir, "subject\n\nKey: value\n"), Err(VcsError::Unavailable), "message_trailers");
    assert_eq!(UnsupportedVcs.bytes_only_reached_by(dir, &["refs/heads/main".into()]), Err(VcsError::Unavailable), "bytes_only_reached_by");
    assert_eq!(UnsupportedVcs.listing_size(dir, crate::Listing::Status), Err(VcsError::Unavailable), "listing_size");
}

#[test]
fn ref_write_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    let moves = [crate::RefMove {
        name: "refs/heads/main".into(),
        expected: crate::Expected::MustNotExist,
        new: Some(Revision("a".repeat(40))),
    }];
    assert_eq!(UnsupportedVcs.move_refs(dir, &moves, None), Err(VcsError::Unavailable), "move_refs");
    assert_eq!(UnsupportedVcs.put_on_branch(dir, "refs/heads/main", None), Err(VcsError::Unavailable), "put_on_branch");
}

#[test]
fn object_write_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    let id = Revision("a".repeat(40));
    assert_eq!(UnsupportedVcs.commit_tree(dir, &id, &[], "m", None, None), Err(VcsError::Unavailable), "commit_tree");
    assert_eq!(UnsupportedVcs.commit_with_hooks(dir, &id, &[], "m", None, None), Err(VcsError::Unavailable), "commit_with_hooks");
    assert_eq!(UnsupportedVcs.message_with_trailers(dir, "m", &[]), Err(VcsError::Unavailable), "message_with_trailers");
}

#[test]
fn tree_write_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    let id = Revision("a".repeat(40));
    assert_eq!(UnsupportedVcs.merge_trees(dir, &id, &id, None, &id), Err(VcsError::Unavailable), "merge_trees");
    assert_eq!(UnsupportedVcs.replay_onto(dir, &id, "refs/heads/main", &id, &id), Err(VcsError::Unavailable), "replay_onto");
    assert_eq!(UnsupportedVcs.can_replay(dir), Err(VcsError::Unavailable), "can_replay");
    assert_eq!(UnsupportedVcs.files_as_tree(dir, &id, &[]), Err(VcsError::Unavailable), "files_as_tree");
    assert_eq!(UnsupportedVcs.index_as_tree(dir), Err(VcsError::Unavailable), "index_as_tree");
    assert_eq!(UnsupportedVcs.tree_with_paths(dir, &id, &id, &[]), Err(VcsError::Unavailable), "tree_with_paths");
}

#[test]
fn working_copy_write_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    let id = Revision("a".repeat(40));
    let paths = ["d".to_string()];
    assert_eq!(UnsupportedVcs.set_index(dir, &id), Err(VcsError::Unavailable), "set_index");
    assert_eq!(UnsupportedVcs.move_working_copy(dir, &id, &id), Err(VcsError::Unavailable), "move_working_copy");
    assert_eq!(UnsupportedVcs.write_paths_from(dir, &id, &paths), Err(VcsError::Unavailable), "write_paths_from");
    assert_eq!(
        UnsupportedVcs.make_empty_working_copy(dir, Path::new("/any/copy"), &id, None),
        Err(VcsError::Unavailable),
        "make_empty_working_copy"
    );
    assert_eq!(UnsupportedVcs.fill_working_copy(dir), Err(VcsError::Unavailable), "fill_working_copy");
    assert_eq!(UnsupportedVcs.choose_paths(dir, &paths), Err(VcsError::Unavailable), "choose_paths");
    assert_eq!(UnsupportedVcs.add_paths(dir, &paths), Err(VcsError::Unavailable), "add_paths");
    assert_eq!(
        UnsupportedVcs.remove_working_copy(dir, Path::new("/any/copy"), false),
        Err(VcsError::Unavailable),
        "remove_working_copy"
    );
}

#[test]
fn remote_write_questions_default_to_unavailable() {
    let dir = Path::new("/any");
    let pushes = [crate::RefPush {
        local: Some(Revision("a".repeat(40))),
        remote_ref: "refs/heads/main".into(),
        check: crate::PushCheck::MustNotExist,
    }];
    assert_eq!(UnsupportedVcs.fetch_ref(dir, "origin", "refs/heads/a", "refs/heads/b"), Err(VcsError::Unavailable), "fetch_ref");
    assert_eq!(UnsupportedVcs.push_refs(dir, "origin", &pushes, None), Err(VcsError::Unavailable), "push_refs");
    assert_eq!(UnsupportedVcs.pack_store(dir), Err(VcsError::Unavailable), "pack_store");
}

#[test]
fn system_version_defaults_to_unavailable() {
    assert_eq!(UnsupportedVcs.system_version(Path::new("/any")), Err(VcsError::Unavailable));
}
