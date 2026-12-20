// codechi:test zut
use crate::git_read_failure::git_read_failure;
use ccvcslib_data::{VcsError, VcsFailure};
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

/// A row: its name, the stream, the read error, the raw wait status, git's args and the answer wanted.
type Row<'a> = (&'a str, &'a str, Option<&'a io::Error>, i32, &'a [&'a str], VcsError);

fn failure(message: &str, exit_status: Option<i32>, args: &[&str], signal: Option<i32>) -> VcsError {
    VcsError::Failed({
        let mut value = VcsFailure::new("", None);
        value.message = message.into();
        value.exit_status = exit_status;
        value.args = args.iter().map(|arg| arg.to_string()).collect();
        value.signal = signal;
        value.os_error = None;
        value
    })
}

#[test]
fn git_read_failure_names_the_stream_and_the_read_error_and_keeps_the_run() {
    let eio = io::Error::from_raw_os_error(libc::EIO);
    let boom = io::Error::other("boom");
    let rows: [Row; 6] = [
        (
            "stdout read error with an OS error",
            "stdout",
            Some(&eio),
            0,
            &["log"],
            failure("git's stdout could not be read: Input/output error (os error 5)", None, &["log"], None),
        ),
        (
            "stderr read error with no OS code",
            "stderr",
            Some(&boom),
            0,
            &["log"],
            failure("git's stderr could not be read: boom", None, &["log"], None),
        ),
        (
            "reader panicked",
            "stdout",
            None,
            0,
            &["log"],
            failure("the reader of git's stdout panicked", None, &["log"], None),
        ),
        (
            "exit code 1",
            "stdout",
            None,
            256,
            &["log"],
            failure("the reader of git's stdout panicked", Some(1), &["log"], None),
        ),
        (
            "killed by signal 9",
            "stderr",
            None,
            9,
            &["log"],
            failure("the reader of git's stderr panicked", None, &["log"], Some(9)),
        ),
        (
            "args masked",
            "stdout",
            None,
            0,
            &["fetch", "https://u:p@h/x"],
            failure("the reader of git's stdout panicked", None, &["fetch", "https://***@h/x"], None),
        ),
    ];
    for (name, stream, error, raw_status, args, want) in rows {
        assert_eq!(git_read_failure(stream, error, &ExitStatus::from_raw(raw_status), args), want, "{name}");
    }
}
