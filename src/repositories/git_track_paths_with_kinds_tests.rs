// codechi:test zut
use crate::{GitVcs, RevisionEntryKind, Vcs, VcsError};
use std::path::Path;

/// Paths with their kinds, and the Failed message expected (None for Ok).
type Row<'a> = (&'a [(&'a str, RevisionEntryKind)], Option<&'a str>);

/// On a folder that does not exist a git run would be NotAWorkingCopy, so Ok or Failed here means git never ran.
#[test]
fn track_paths_with_kinds_answers_before_git_runs() {
    use RevisionEntryKind::{ExecutableFile, File, Folder, Link};
    let rows: [Row; 4] = [
        (&[], None),
        (&[("a\0b", File)], Some(r#"path contains NUL: "a\0b""#)),
        (&[("run.sh", ExecutableFile), ("nul\0link", Link)], Some(r#"path contains NUL: "nul\0link""#)),
        (&[("run.sh", ExecutableFile), ("src", Folder)], Some(r#""src" cannot be recorded as Folder"#)),
    ];
    for (paths, expected) in rows {
        let paths: Vec<(String, RevisionEntryKind)> = paths.iter().map(|(path, kind)| (path.to_string(), *kind)).collect();
        let reply = GitVcs::default().track_paths_with_kinds(Path::new("/nonexistent-vcs-track-paths-kinds"), &paths);
        match (reply, expected) {
            (Ok(()), None) => {}
            (Err(VcsError::Failed(failure)), Some(message)) => assert_eq!(failure.message, message, "{paths:?}"),
            (other, _) => panic!("{paths:?}: {other:?}"),
        }
    }
}
