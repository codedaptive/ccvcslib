// codechi:test zit
//! Reads leave a stale real index untouched.

use std::path::Path;
use ccvcslib::{ChangesSince, GitVcs, Revision, Vcs};
use crate::git_fixture::{assert_index_unchanged, git_out, stale_file_and_index_snapshot};
use crate::test_repo::{init_repo, TempDir};

#[test]
fn reads_leave_index_untouched() {
    let rows = [
        "revision", "resolve_revision", "changed_between", "changes_revision", "changes_last_revision",
        "dirty_paths", "tracked_changes", "files", "is_ignored", "ignored_folders", "ignore_rule_files",
        "nested_repositories", "untracked_folders", "shared_store", "sibling_working_copies", "working_copy_root",
        "revision_distance", "common_ancestor", "uncommitted_paths", "file_at_revision", "files_at_revision",
        "stored_contents", "stored_contents_up_to", "stored_file_size",
        "tracked_entries", "file_bytes_at_revision", "added_lines", "nested_repository_pins",
        "uncommitted_diff", "untracked_entries", "working_tree_diff",
    ];
    let mut failures = Vec::new();
    for row in rows {
        let result = std::panic::catch_unwind(|| {
            let tmp = TempDir::new("read-index");
            let repo = init_repo(&tmp.join("repo"));
            crate::test_repo::git(&repo, &["commit", "--allow-empty", "-q", "-m", "second"]);
            let revision = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
            let blob = git_out(&repo, &["rev-parse", "HEAD:README.md"]);
            let before = stale_file_and_index_snapshot(&repo);
            let vcs = GitVcs::default();
            match row {
                "revision" => { vcs.revision(&repo).unwrap(); }
                "resolve_revision" => { vcs.resolve_revision(&repo, "HEAD").unwrap(); }
                "changed_between" => { vcs.changed_between(&repo, &revision, &revision).unwrap(); }
                "changes_revision" => { vcs.changes(&repo, &ChangesSince::Revision(revision.clone())).unwrap(); }
                "changes_last_revision" => { vcs.changes(&repo, &ChangesSince::LastRevision).unwrap(); }
                "dirty_paths" => { vcs.dirty_paths(&repo).unwrap(); }
                "tracked_changes" => { vcs.tracked_changes(&repo).unwrap(); }
                "files" => { vcs.files(&repo).unwrap(); }
                "is_ignored" => { vcs.is_ignored(&repo, Path::new("README.md")).unwrap(); }
                "ignored_folders" => { vcs.ignored_folders(&repo).unwrap(); }
                "ignore_rule_files" => { vcs.ignore_rule_files(&repo).unwrap(); }
                "nested_repositories" => { vcs.nested_repositories(&repo).unwrap(); }
                "untracked_folders" => { vcs.untracked_folders(&repo).unwrap(); }
                "shared_store" => { vcs.shared_store(&repo).unwrap(); }
                "sibling_working_copies" => { vcs.sibling_working_copies(&repo).unwrap(); }
                "working_copy_root" => { vcs.working_copy_root(&repo).unwrap(); }
                "revision_distance" => { vcs.revision_distance(&repo, &revision, &revision).unwrap(); }
                "common_ancestor" => { vcs.common_ancestor(&repo, "HEAD").unwrap(); }
                "uncommitted_paths" => { vcs.uncommitted_paths(&repo).unwrap(); }
                "file_at_revision" => { vcs.file_at_revision(&repo, &revision, "README.md").unwrap(); }
                "files_at_revision" => { vcs.files_at_revision(&repo, &revision).unwrap(); }
                "stored_contents" => { vcs.stored_contents(&repo, &[blob]).unwrap(); }
                "stored_contents_up_to" => { vcs.stored_contents_up_to(&repo, &[blob], 4).unwrap(); }
                "stored_file_size" => { vcs.stored_file_size(&repo, &revision, Path::new("README.md")).unwrap(); }
                "tracked_entries" => { vcs.tracked_entries(&repo).unwrap(); }
                "file_bytes_at_revision" => { vcs.file_bytes_at_revision(&repo, &revision, "README.md").unwrap(); }
                "added_lines" => { vcs.added_lines(&repo, &revision, &["README.md".into()]).unwrap(); }
                "nested_repository_pins" => { vcs.nested_repository_pins(&repo).unwrap(); }
                "uncommitted_diff" => { vcs.uncommitted_diff(&repo).unwrap(); }
                "untracked_entries" => { vcs.untracked_entries(&repo).unwrap(); }
                "working_tree_diff" => { vcs.working_tree_diff(&repo, &revision).unwrap(); }
                _ => unreachable!(),
            }
            assert_index_unchanged(&repo, before, row);
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
