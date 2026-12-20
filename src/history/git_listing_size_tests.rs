// codechi:test zut
use crate::{GitVcs, Listing, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn listing_size_refuses_a_revision_or_path_git_must_not_see_before_git_runs() {
    let full = Revision("a".repeat(40));
    let short = Revision("abcd".into());
    let paths = |path: &str| vec![path.to_string()];
    // The folder does not exist, so a run would answer NotAWorkingCopy; each row must be Failed before any run.
    for (label, listing, message) in [
        ("log, short base", Listing::LogWithPatches { base: short.clone(), tip: full.clone(), paths: vec![] }, Some("not a revision id")),
        ("log, option tip", Listing::LogWithPatches { base: full.clone(), tip: Revision("--all".into()), paths: vec![] }, Some("not a revision id")),
        ("diff, 41-digit from", Listing::Diff { from: Revision("a".repeat(41)), to: full.clone(), paths: vec![] }, Some("not a revision id")),
        ("diff, name to", Listing::Diff { from: full.clone(), to: Revision("HEAD".into()), paths: vec![] }, Some("not a revision id")),
        ("log, option path", Listing::LogWithPatches { base: full.clone(), tip: full.clone(), paths: paths("--output=x") }, None),
        ("diff, option path", Listing::Diff { from: full.clone(), to: full.clone(), paths: paths("-p") }, None),
        ("working copy, option path", Listing::DiffToWorkingCopy { paths: paths("-x") }, None),
        ("working copy, NUL path", Listing::DiffToWorkingCopy { paths: paths("a\0b") }, None),
    ] {
        let Err(VcsError::Failed(failure)) = GitVcs::default().listing_size(Path::new("/nonexistent"), listing) else {
            panic!("{label}: not refused before git runs");
        };
        assert_eq!(failure.exit_status, None, "{label}");
        if let Some(message) = message {
            assert_eq!(failure.message, message, "{label}");
        }
    }
}
