// codechi:test zut
//! Unit tests of `exit_error_with_stdout`: what a git exit's stdout and stderr become.

use crate::exit_error_with_stdout::exit_error_with_stdout;
use ccvcslib_data::{VcsError, VcsFailure};

fn failed(message: &str, exit_status: Option<i32>) -> VcsError {
    VcsError::Failed(VcsFailure::new(message, exit_status))
}

#[test]
fn exit_error_with_stdout_joins_trimmed_stdout_and_stderr() {
    let rows: [(&str, Option<i32>, &str, &str, VcsError); 8] = [
        ("both", Some(1), "pre-stdout\n", "pre-stderr\n", failed("pre-stdout\npre-stderr", Some(1))),
        ("stdout only", Some(1), "pre-stdout\n", "", failed("pre-stdout", Some(1))),
        ("stderr only", Some(1), "", "pre-stderr\n", failed("pre-stderr", Some(1))),
        ("both empty", Some(1), "", "", failed("", Some(1))),
        ("trimmed", Some(2), "  \n out \n\n", "\t err  \n", failed("out\nerr", Some(2))),
        ("not a repository", Some(128), "", "fatal: not a git repository\n", VcsError::NotAWorkingCopy),
        ("no status", None, "out\n", "err\n", failed("out\nerr", None)),
        (
            "credentials in stdout", Some(1), "remote: https://u:p/w@h/r\n", "rejected\n",
            failed("remote: https://***@h/r\nrejected", Some(1)),
        ),
    ];
    for (case, status, stdout, stderr, expected) in rows {
        assert_eq!(exit_error_with_stdout(status, stdout.as_bytes(), stderr.as_bytes()), expected, "{case}");
    }
}
