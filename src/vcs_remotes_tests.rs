// codechi:test zut
use crate::{GitVcs, PushCheck, RefPush, Revision, VcsError, VcsRemotes};
use std::path::Path;

/// Writes no method, so every call answers with the trait's default.
struct NoCapability;

impl VcsRemotes for NoCapability {}

fn push_urls(vcs: &impl VcsRemotes, remote: &str) -> Result<Vec<String>, VcsError> {
    vcs.remote_push_urls(Path::new("/nonexistent-ccvcslib-test"), remote)
}

#[test]
fn every_vcs_remotes_method_defaults_to_unavailable() {
    macro_rules! assert_unavailable {
        ($($method:ident($($arg:expr),*)),+ $(,)?) => {{
            let rows = [$((stringify!($method), matches!(NoCapability.$method($($arg),*), Err(VcsError::Unavailable)))),+];
            let answered: Vec<_> = rows.iter().filter_map(|(name, unavailable)| (!unavailable).then_some(*name)).collect();
            assert!(answered.is_empty(), "not Unavailable by default: {answered:?}");
        }};
    }
    let dir = Path::new("/nonexistent-ccvcslib-test");
    let pushes = [RefPush {
        local: Some(Revision("a".repeat(40))),
        remote_ref: "refs/heads/main".into(),
        check: PushCheck::MustNotExist,
    }];
    assert_unavailable!(
        remote_refs(dir, "origin", &[]),
        remote_push_urls(dir, "origin"),
        fetch_ref(dir, "origin", "refs/heads/a", "refs/heads/b"),
        push_refs(dir, "origin", &pushes, None),
        push_refs_atomic(dir, "origin", &pushes, None),
        push_refs_with_messages(dir, "origin", &pushes, None),
        push_refs_atomic_with_messages(dir, "origin", &pushes, None),
    );
}

#[test]
fn git_vcs_answers_through_vcs_remotes() {
    // An empty remote name is Failed before anything runs.
    assert_eq!(push_urls(&GitVcs::default(), ""), Err(VcsError::Failed("not a usable remote name".into())));
}
