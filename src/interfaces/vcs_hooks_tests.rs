// codechi:test zut
use crate::{GitVcs, HookedCommit, Revision, VcsError, VcsHooks};
use std::path::Path;

/// Writes no method, so every call answers with the trait's default.
struct NoCapability;

impl VcsHooks for NoCapability {}

fn commit(vcs: &impl VcsHooks, tree: &Revision) -> Result<HookedCommit, VcsError> {
    vcs.commit_with_hooks(Path::new("/nonexistent-ccvcslib-test"), tree, &[], "m", None, None)
}

#[test]
fn every_vcs_hooks_method_defaults_to_unavailable() {
    let (dir, id) = (Path::new("/nonexistent-ccvcslib-test"), Revision("a".repeat(40)));
    let rows = [
        ("hooks_folder", matches!(NoCapability.hooks_folder(dir), Err(VcsError::Unavailable))),
        ("commit_with_hooks", matches!(commit(&NoCapability, &id), Err(VcsError::Unavailable))),
        (
            "commit_with_hooks_signed_if_configured",
            matches!(
                NoCapability.commit_with_hooks_signed_if_configured(dir, &id, &[], "m", None, None),
                Err(VcsError::Unavailable)
            ),
        ),
    ];
    let answered: Vec<_> = rows.iter().filter_map(|(name, unavailable)| (!unavailable).then_some(*name)).collect();
    assert!(answered.is_empty(), "not Unavailable by default: {answered:?}");
}

#[test]
fn git_vcs_answers_through_vcs_hooks() {
    // A tree id that is not hex is Failed before anything runs.
    let tree = Revision("z".repeat(40));
    assert_eq!(commit(&GitVcs::default(), &tree), Err(VcsError::Failed("not a revision id".into())));
}
