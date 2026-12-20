// codechi:test zut
use ccvcslib_run_api::GitReply;
use crate::ref_value_reply::ref_value_reply;
use ccvcslib_data::{Revision, VcsError, VcsFailure};

const A: &str = "1111111111111111111111111111111111111111";
const NAME: &str = "refs/heads/main";

/// One case: its name, git's reply, and the answer expected.
type Row = (&'static str, GitReply, Result<Option<Revision>, VcsError>);

#[test]
fn ref_value_reply_reads_the_one_line_absent_as_none_and_other_errors_as_errors() {
    let found = format!("{A} {NAME}\n");
    let other_name = format!("{A} refs/heads/other\n");
    let two_lines = format!("{A} {NAME}\n{A} {NAME}\n");
    let rows: Vec<Row> = vec![
        ("found", GitReply::Ok(found.into_bytes()), Ok(Some(Revision(A.into())))),
        (
            "absent",
            GitReply::Exit {
                status: Some(128),
                stderr: "fatal: 'refs/heads/main' - not a valid ref\n".into(),
                args: Vec::new(),
                signal: None,
            },
            Ok(None),
        ),
        (
            "another name",
            GitReply::Ok(other_name.into_bytes()),
            Err(VcsError::Failed("not one show-ref line for \"refs/heads/main\"".into())),
        ),
        (
            "two lines",
            GitReply::Ok(two_lines.into_bytes()),
            Err(VcsError::Failed("not one show-ref line for \"refs/heads/main\"".into())),
        ),
        (
            "empty success",
            GitReply::Ok(Vec::new()),
            Err(VcsError::Failed("not one show-ref line for \"refs/heads/main\"".into())),
        ),
        (
            "not a repository",
            GitReply::Exit {
                status: Some(128),
                stderr: "fatal: not a git repository (or any parent)\n".into(),
                args: Vec::new(),
                signal: None,
            },
            Err(VcsError::NotAWorkingCopy),
        ),
        (
            "another 128",
            GitReply::Exit {
                status: Some(128),
                stderr: "fatal: 'refs/heads/x' - not a valid ref\n".into(),
                args: Vec::new(),
                signal: None,
            },
            Err(VcsError::Failed(VcsFailure::new("fatal: 'refs/heads/x' - not a valid ref", Some(128)))),
        ),
        ("unavailable", GitReply::Unavailable, Err(VcsError::Unavailable)),
    ];
    for (case, reply, expected) in rows {
        assert_eq!(ref_value_reply(reply, NAME), expected, "{case}");
    }
}
