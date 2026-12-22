// codechi:test zut
use super::read_ignore_level;
use ccvcslib_data::{IgnorePattern, VcsError};
use ccvcslib_run_api::{GitFilesAsked::ReadBytes, ScriptedGitFiles, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn rules() {
    for (rel, content, start, glob) in [
        ("", "\\#name\n", 0, "\\#name"),
        ("sub", "space  \n", 4, "space"),
        ("a/b", "*.log", 4, "*.log"),
    ] {
        let files = ScriptedGitFiles::new(vec![("dir/.gitignore".into(), File(content.into()))], None);
        let pattern = IgnorePattern { glob: glob.into(), negated: false, anchored: false, folder_only: false };
        assert_eq!(read_ignore_level(&files, Path::new("dir"), rel.as_bytes()), Ok((start, vec![pattern])));
        assert_eq!(files.asked(), [ReadBytes("dir/.gitignore".into())]);
    }
    let absent = ScriptedGitFiles::new(vec![], None);
    assert_eq!(read_ignore_level(&absent, Path::new("dir"), b""), Ok((0, vec![])));
    let files = ScriptedGitFiles::new(vec![("dir/.gitignore".into(), Refused(ErrorKind::PermissionDenied))], None);
    assert!(matches!(read_ignore_level(&files, Path::new("dir"), b""),
        Err(VcsError::Failed(f)) if f.message.contains(".gitignore")));
}
