// codechi:test zut
use crate::classify_fetch_ref;
use ccvcslib_run_api::GitReply;
use ccvcslib_data::{FetchOutcome, VcsError, VcsFailure};

#[test]
fn classify_fetch_ref_reads_missing_source_from_git_refusal_line() {
    let exit = |status: i32, stderr: &str| GitReply::Exit {
        status: Some(status),
        stderr: stderr.into(),
        args: Vec::new(),
        signal: None,
    };
    let failed = |message: &str, status: i32| {
        Err(VcsError::Failed(VcsFailure::new(message, Some(status))))
    };
    let missing = "fatal: couldn't find remote ref refs/heads/a\n";
    let rows = [
        ("ok", GitReply::Ok(Vec::new()), Ok(FetchOutcome::Fetched)),
        ("missing", exit(128, missing), Ok(FetchOutcome::MissingSource)),
        (
            "warning then missing",
            exit(128, "warning: unable to access '/x/.config/git/attributes': Permission denied\nfatal: couldn't find remote ref refs/heads/a\n"),
            Ok(FetchOutcome::MissingSource),
        ),
        (
            "warning then another ref",
            exit(128, "warning: unable to access '/x/.config/git/attributes': Permission denied\nfatal: couldn't find remote ref refs/heads/b\n"),
            failed("warning: unable to access '/x/.config/git/attributes': Permission denied\nfatal: couldn't find remote ref refs/heads/b", 128),
        ),
        (
            "missing, no newline",
            exit(128, "fatal: couldn't find remote ref refs/heads/a"),
            Ok(FetchOutcome::MissingSource),
        ),
        (
            "fatal text inside a warning",
            exit(128, "warning: fatal: couldn't find remote ref refs/heads/a\n"),
            failed("warning: fatal: couldn't find remote ref refs/heads/a", 128),
        ),
        (
            "ref extension",
            exit(128, "fatal: couldn't find remote ref refs/heads/ab\n"),
            failed("fatal: couldn't find remote ref refs/heads/ab", 128),
        ),
        (
            "ref prefix",
            exit(128, "fatal: couldn't find remote ref refs/heads/\n"),
            failed("fatal: couldn't find remote ref refs/heads/", 128),
        ),
        (
            "crlf line",
            exit(128, "fatal: couldn't find remote ref refs/heads/a\r\n"),
            failed("fatal: couldn't find remote ref refs/heads/a", 128),
        ),
        ("missing text, exit 1", exit(1, missing), failed("fatal: couldn't find remote ref refs/heads/a", 1)),
        ("other 128", exit(128, "fatal: refusing to fetch into branch\n"), failed("fatal: refusing to fetch into branch", 128)),
        (
            "another ref",
            exit(128, "fatal: couldn't find remote ref refs/heads/b\n"),
            failed("fatal: couldn't find remote ref refs/heads/b", 128),
        ),
        ("unavailable", GitReply::Unavailable, Err(VcsError::Unavailable)),
    ];
    for (name, reply, answer) in rows {
        assert_eq!(classify_fetch_ref(reply, "refs/heads/a"), answer, "{name}");
    }
}
