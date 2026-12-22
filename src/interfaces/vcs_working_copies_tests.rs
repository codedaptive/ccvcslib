// codechi:test zut
use crate::{GitVcs, Revision, VcsError, VcsWorkingCopies};
use std::path::Path;

/// Writes no method, so every call answers with the trait's default.
struct NoCapability;

impl VcsWorkingCopies for NoCapability {}

fn choose(vcs: &impl VcsWorkingCopies, paths: &[String]) -> Result<(), VcsError> {
    vcs.choose_paths(Path::new("/nonexistent-ccvcslib-test"), paths)
}

#[test]
fn every_vcs_working_copies_method_defaults_to_unavailable() {
    macro_rules! assert_unavailable {
        ($($method:ident($($arg:expr),*)),+ $(,)?) => {{
            let rows = [$((stringify!($method), matches!(NoCapability.$method($($arg),*), Err(VcsError::Unavailable)))),+];
            let answered: Vec<_> = rows.iter().filter_map(|(name, unavailable)| (!unavailable).then_some(*name)).collect();
            assert!(answered.is_empty(), "not Unavailable by default: {answered:?}");
        }};
    }
    let (dir, id) = (Path::new("/nonexistent-ccvcslib-test"), Revision("a".repeat(40)));
    let (copy, paths) = (dir.join("copy"), ["d".to_string()]);
    assert_unavailable!(
        make_working_copy_at(dir, &id, &copy),
        make_repository(dir),
        copy_repository_at(dir, &id, &copy),
        set_index(dir, &id),
        move_working_copy(dir, &id, &id),
        write_paths_from(dir, &id, &paths),
        make_empty_working_copy(dir, &copy, &id, None),
        fill_working_copy(dir),
        choose_paths(dir, &paths),
        add_paths(dir, &paths),
        remove_working_copy(dir, &copy, false),
        sparse_off(dir),
    );
}

#[test]
fn git_vcs_answers_through_vcs_working_copies() {
    // A path starting with `-` is Failed naming it before anything runs.
    assert_eq!(choose(&GitVcs::default(), &["-x".into()]), Err(VcsError::Failed(r#"not a usable path: "-x""#.into())));
}
