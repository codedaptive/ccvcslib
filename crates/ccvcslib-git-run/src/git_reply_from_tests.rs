// codechi:test zut
use ccvcslib_run_api::GitReply;
use crate::git_reply_from::git_reply_from;
use ccvcslib_data::{Stop, VcsError, VcsFailure};
use std::os::unix::process::ExitStatusExt;
use std::process::{ExitStatus, Output};

fn ran(raw: i32, stdout: &[u8], stderr: &[u8]) -> Result<Output, VcsError> {
    Ok(Output { status: ExitStatus::from_raw(raw), stdout: stdout.to_vec(), stderr: stderr.to_vec() })
}

fn exit(status: Option<i32>, stderr: &str, signal: Option<i32>) -> GitReply {
    let args = vec!["fetch".to_string(), "https://***@host/x".to_string()];
    GitReply::Exit { status, stderr: stderr.to_string(), args, signal }
}

#[test]
fn git_reply_from_reads_each_exit_and_error_as_its_reply() {
    let args = ["fetch", "https://user:secret@host/x"];
    let rows = [
        ("exit 0 answers stdout untrimmed", ran(0, b" out\n", b"warn"), GitReply::Ok(b" out\n".to_vec())),
        ("exit 1: code, stderr, args", ran(1 << 8, b"dropped", b"fatal: no\n"), exit(Some(1), "fatal: no\n", None)),
        ("stderr read as lossy UTF-8", ran(128 << 8, b"", b"bad \xff"), exit(Some(128), "bad \u{FFFD}", None)),
        ("killed by 9 answers the signal, no code", ran(9, b"", b""), exit(None, "", Some(9))),
        ("Unavailable", Err(VcsError::Unavailable), GitReply::Unavailable),
        ("Failed keeps its failure", Err(VcsError::Failed("lost".into())), GitReply::Failed(VcsFailure::from("lost"))),
        ("NotAWorkingCopy", Err(VcsError::NotAWorkingCopy), GitReply::NotAWorkingCopy),
        (
            "Stopped answers Unavailable",
            Err(VcsError::Stopped { stop: Stop::Cancelled, locks_left: Vec::new() }),
            GitReply::Unavailable,
        ),
    ];
    for (name, output, expected) in rows {
        assert_eq!(git_reply_from(output, &args), expected, "{name}");
    }
}
