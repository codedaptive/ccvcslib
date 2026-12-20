// codechi:test zut
use crate::parse_checked_out::parse_checked_out;
use ccvcslib_data::{CheckedOut, Revision, VcsError};

const A: &str = "1111111111111111111111111111111111111111";

/// One case: its name, the status output, and the answer expected.
type Row = (&'static str, String, Result<CheckedOut, VcsError>);

fn checked(branch: Option<&str>, revision: Option<&str>) -> Result<CheckedOut, VcsError> {
    Ok(CheckedOut { branch: branch.map(String::from), revision: revision.map(|id| Revision(id.into())) })
}

fn failed(message: &str) -> Result<CheckedOut, VcsError> {
    Err(VcsError::Failed(message.into()))
}

#[test]
fn parse_checked_out_reads_the_branch_and_commit_headers() {
    let entry = format!("1 .M N... 100644 100644 100644 {A} {A} README.md");
    let rows: Vec<Row> = vec![
        ("on a branch", format!("# branch.oid {A}\0# branch.head main\0"), checked(Some("refs/heads/main"), Some(A))),
        (
            "entries after the headers",
            format!("# branch.oid {A}\0# branch.head main\0{entry}\0"),
            checked(Some("refs/heads/main"), Some(A)),
        ),
        ("a nested name", format!("# branch.oid {A}\0# branch.head feat/é\0"), checked(Some("refs/heads/feat/é"), Some(A))),
        ("detached", format!("# branch.oid {A}\0# branch.head (detached)\0"), checked(None, Some(A))),
        ("unborn", "# branch.oid (initial)\0# branch.head main\0".to_string(), checked(Some("refs/heads/main"), None)),
        (
            "HEAD outside refs/heads, glibc and macOS",
            format!("# branch.oid {A}\0# branch.head (null)\0"),
            failed("HEAD names no branch git status can show"),
        ),
        (
            "HEAD outside refs/heads, Git for Windows",
            format!("# branch.oid {A}\0# branch.head (NULL)\0"),
            failed("HEAD names no branch git status can show"),
        ),
        (
            "no name for HEAD",
            format!("# branch.oid {A}\0# branch.head (unknown)\0"),
            failed("HEAD names no branch git status can show"),
        ),
        ("no head header", format!("# branch.oid {A}\0"), failed("no branch headers")),
        ("no oid header", "# branch.head main\0".to_string(), failed("no branch headers")),
        ("nothing", String::new(), failed("no branch headers")),
        ("not an id", "# branch.oid zz\0# branch.head main\0".to_string(), failed("not a branch.oid value: \"zz\"")),
        ("an empty name", format!("# branch.oid {A}\0# branch.head \0"), failed("not a branch.head value: \"\"")),
    ];
    for (case, status, expected) in rows {
        assert_eq!(parse_checked_out(status.as_bytes()), expected, "{case}");
    }
    let mut not_utf8 = format!("# branch.oid {A}\0# branch.head caf").into_bytes();
    not_utf8.extend_from_slice(b"\xe9\0");
    assert_eq!(parse_checked_out(&not_utf8), failed("not a branch.head value: \"caf\u{fffd}\""), "not UTF-8");
}
