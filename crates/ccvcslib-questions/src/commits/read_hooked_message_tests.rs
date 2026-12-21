// codechi:test zut
use super::read_hooked_message;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::{GitFilesAsked, ScriptedGitFiles, ScriptedPath::{File, Refused}};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn read_hooked_message_contract() {
    let path = Path::new("message");
    for (case, entry, expected) in [
        ("edited", File(b"body \n\n".to_vec()), Ok("body \n\n".into())),
        ("NUL", File(vec![0]), Err("message contains NUL")),
        ("encoding", File(vec![255]), Err("hooked message is not UTF-8")),
        ("read", Refused(ErrorKind::PermissionDenied), Err("cannot read the message back: permission denied")),
    ] {
        let files = ScriptedGitFiles::new(vec![(path.into(), entry)], None);
        assert_eq!(read_hooked_message(&files, path), expected.map_err(|e| VcsError::Failed(e.into())), "{case}");
        assert_eq!(files.asked(), [GitFilesAsked::ReadBytes("message".into())], "{case}");
    }
}
