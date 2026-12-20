// codechi:test zut
use crate::{Expected, GitVcs, MoveRefsOutcome, RefMove, Revision, VcsError, VcsWrites};
use std::path::Path;

/// Writes no method, so every call answers with the trait's default.
struct NoCapability;

impl VcsWrites for NoCapability {}

fn move_nothing(vcs: &impl VcsWrites) -> Result<MoveRefsOutcome, VcsError> {
    vcs.move_refs(Path::new("/nonexistent-ccvcslib-test"), &[], None)
}

#[test]
fn every_vcs_writes_method_defaults_to_unavailable() {
    macro_rules! assert_unavailable {
        ($($method:ident($($arg:expr),*)),+ $(,)?) => {{
            let rows = [$((stringify!($method), matches!(NoCapability.$method($($arg),*), Err(VcsError::Unavailable)))),+];
            let answered: Vec<_> = rows.iter().filter_map(|(name, unavailable)| (!unavailable).then_some(*name)).collect();
            assert!(answered.is_empty(), "not Unavailable by default: {answered:?}");
        }};
    }
    let (dir, id) = (Path::new("/nonexistent-ccvcslib-test"), Revision("a".repeat(40)));
    let moves = [RefMove { name: "refs/heads/main".into(), expected: Expected::MustNotExist, new: Some(id.clone()) }];
    assert_unavailable!(
        record_nested_repository(dir, "p", &id),
        track_paths_with_kinds(dir, &[]),
        stage_all(dir),
        commit_index(dir, "n", "e", "m"),
        move_refs(dir, &moves, None),
        put_on_branch(dir, "refs/heads/main", None),
        commit_tree(dir, &id, &[], "m", None, None),
        commit_tree_signed_if_configured(dir, &id, &[], "m", None, None),
        merge_trees(dir, &id, &id, None, &id),
        replay_onto(dir, &id, "refs/heads/main", &id, &id),
        files_as_tree(dir, &id, &[]),
        index_as_tree(dir),
        tree_with_paths(dir, &id, &id, &[]),
        pack_store(dir),
        write_blob(dir, b"x"),
        tree_of_entries(dir, &[]),
    );
}

#[test]
fn git_vcs_answers_through_vcs_writes() {
    // No moves is Moved without running anything, so the folder need not exist.
    assert_eq!(move_nothing(&GitVcs::default()), Ok(MoveRefsOutcome::Moved));
}
