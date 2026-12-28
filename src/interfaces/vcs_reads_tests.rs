// codechi:test zut
use crate::{ChangesSince, GitVcs, Listing, Revision, SeriesRange, VcsError, VcsReads};
use std::path::{Path, PathBuf};

const DIR: &str = "/nonexistent-ccvcslib-test";

/// A test double that is only `VcsReads`, not a `Vcs`: its own impl builds beside the blanket impl, and it writes only
/// the method its tests ask.
struct ReadsOnly;

impl VcsReads for ReadsOnly {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("reads-only double".into()))
    }
}

/// Writes no method, so every call answers with the trait's default.
struct NoCapability;

impl VcsReads for NoCapability {}

fn checked_out_revision(vcs: &impl VcsReads) -> Result<Revision, VcsError> {
    vcs.revision(Path::new(DIR))
}

fn main_ref(vcs: &impl VcsReads) -> Result<Option<Revision>, VcsError> {
    vcs.ref_value(Path::new(DIR), "main")
}

#[test]
fn a_reads_only_double_answers_through_vcs_reads() {
    assert_eq!(checked_out_revision(&ReadsOnly), Ok(Revision("reads-only double".into())));
}

#[test]
fn every_vcs_reads_method_defaults_to_unavailable() {
    macro_rules! assert_unavailable {
        ($($method:ident($($arg:expr),*)),+ $(,)?) => {{
            let rows = [$((stringify!($method), matches!(NoCapability.$method($($arg),*), Err(VcsError::Unavailable)))),+];
            let answered: Vec<_> = rows.iter().filter_map(|(name, unavailable)| (!unavailable).then_some(*name)).collect();
            assert!(answered.is_empty(), "not Unavailable by default: {answered:?}");
        }};
    }
    let (dir, id) = (Path::new(DIR), Revision("a".repeat(40)));
    let range = || SeriesRange { base: id.clone(), tip: id.clone() };
    for (method, answer) in [
        ("ignored_folders", NoCapability.ignored_folders(dir)),
        ("nested_repositories", NoCapability.nested_repositories(dir)),
        ("untracked_folders", NoCapability.untracked_folders(dir)),
    ] {
        assert_eq!(answer, Err::<Vec<PathBuf>, _>(VcsError::Unavailable), "{method}");
    }
    assert_unavailable!(
        revision(dir),
        resolve_revision(dir, "HEAD"),
        changed_between(dir, &id, &id),
        changes(dir, &ChangesSince::LastRevision),
        dirty_paths(dir),
        tracked_changes(dir),
        files(dir),
        is_ignored(dir, Path::new("file")),
        ignore_rule_files(dir),
        own_repository(dir),
        shared_store(dir),
        sibling_working_copies(dir),
        working_copy_root(dir),
        revision_distance(dir, &id, &id),
        common_ancestor(dir, "main"),
        mid_rewrite(dir),
        uncommitted_paths(dir),
        file_at_revision(dir, &id, "f"),
        files_at_revision(dir, &id),
        stored_contents(dir, &[]),
        stored_contents_up_to(dir, &[], 10),
        stored_file_size(dir, &id, Path::new("f")),
        tracked_entries(dir),
        file_bytes_at_revision(dir, &id, "f"),
        added_lines(dir, &id, &[]),
        nested_repository_pins(dir),
        uncommitted_diff(dir),
        untracked_entries(dir),
        working_tree_diff(dir, &id),
        ref_value(dir, "refs/heads/main"),
        refs_under(dir, "refs/"),
        is_valid_ref_name(dir, "refs/heads/main"),
        own_store(dir),
        checked_out(dir),
        working_copy_changes(dir),
        partial_paths(dir),
        commit_details(dir, &id),
        commits_between(dir, &id, &id),
        first_parent_line(dir, &id, &id),
        merge_base(dir, &id, &id),
        is_ancestor(dir, &id, &id),
        change_identity(dir, &id),
        series_comparison(dir, range(), range()),
        tree_entry(dir, &id, Path::new("f")),
        message_trailers(dir, "m"),
        bytes_only_reached_by(dir, &[]),
        listing_size(dir, Listing::Status),
        can_replay(dir),
        message_with_trailers(dir, "m", &[]),
        system_version(dir),
        index_entries(dir),
        commit_signature(dir, &id),
        is_sparse(dir),
        tracks_path(dir, "f"),
        folder_ignored_files(dir),
        folder_ignored_folders(dir),
        sparse_leaves_out(dir, "f"),
        ignore_rule_files_by_role(dir),
        worktree_link(dir),
        head_watch_paths(dir),
        lineage(dir),
        lineage_along(dir, &[]),
        lineage_watch_paths(dir),
        file_kind_settings(dir),
        sparse_patterns(dir),
        sparse_watch_paths(dir),
        config_origin(dir, "a.b"),
        uncommitted_diff_as_stored(dir),
    );
}

#[test]
fn git_vcs_answers_through_vcs_reads() {
    assert_eq!(main_ref(&GitVcs::default()), Err(VcsError::Failed("not a full ref name".into())));
}

#[test]
fn git_vcs_answers_stored_contents_up_to_through_vcs_reads() {
    fn read(vcs: &impl VcsReads) -> Result<Vec<Vec<u8>>, VcsError> {
        vcs.stored_contents_up_to(Path::new(DIR), &["HEAD".into()], 10)
    }
    assert_eq!(read(&GitVcs::default()), Err(VcsError::Failed("not a revision id".into())));
    fn read_file(vcs: &impl VcsReads) -> Result<Option<u64>, VcsError> {
        let dir = Path::new(DIR);
        let revision = Revision("HEAD".into());
        let path = Path::new("file");
        vcs.stored_file_size(dir, &revision, path)
    }
    assert_eq!(read_file(&GitVcs::default()), Err(VcsError::Failed("not a revision id".into())));
}
