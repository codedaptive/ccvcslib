// codechi:test zut
use crate::parse_commit_details::parse_commit_details;
use ccvcslib_data::{CommitDetails, Person, Revision, VcsError};

const ID: &str = "1111111111111111111111111111111111111111";
const TREE: &str = "2222222222222222222222222222222222222222";
const P1: &str = "3333333333333333333333333333333333333333";
const P2: &str = "4444444444444444444444444444444444444444";

fn batch(kind: &str, object: &[u8]) -> Vec<u8> {
    let mut bytes = format!("{ID} {kind} {}\n", object.len()).into_bytes();
    bytes.extend_from_slice(object);
    bytes.push(b'\n');
    bytes
}

fn person(name: &str, email: &str, date: &str) -> Person {
    Person { name: name.into(), email: email.into(), date: date.into() }
}

fn details(parents: &[&str], message: &str) -> CommitDetails {
    CommitDetails {
        tree: Revision(TREE.into()),
        parents: parents.iter().map(|p| Revision(p.to_string())).collect(),
        author: person("A U Thor", "a@example.invalid", "1234567890 +0130"),
        committer: person("C O Mitter", "c@example.invalid", "1234567990 -0230"),
        message: message.into(),
    }
}

#[test]
fn parse_commit_details_reads_the_stored_commit_or_fails() {
    let people = "author A U Thor <a@example.invalid> 1234567890 +0130\n\
                  committer C O Mitter <c@example.invalid> 1234567990 -0230\n";
    let log = b"A U Thor\na@example.invalid\n1234567890 +0130\nC O Mitter\nc@example.invalid\n1234567990 -0230\n\n";
    let root = format!("tree {TREE}\n{people}\nroot\n");
    let merge = format!("tree {TREE}\nparent {P1}\nparent {P2}\n{people}\nmerge\n\nsecond line\n\n");
    let signed = format!(
        "tree {TREE}\nparent {P1}\n{people}encoding UTF-8\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n parent {P2}\n \
         tree {P2}\n -----END PGP SIGNATURE-----\n\nsigned"
    );
    let lower = "abcdef0123456789abcdef0123456789abcdef01";
    let mut lower_header = format!("{lower} commit {}\n", root.len()).into_bytes();
    lower_header.extend_from_slice(root.as_bytes());
    let log_with = |body: &[u8]| [log.as_slice(), body].concat();
    let failed = |message: &str| Err(VcsError::Failed(message.into()));
    let mut bad_message = format!("tree {TREE}\n{people}\n").into_bytes();
    bad_message.extend_from_slice(b"bad \xff\n");
    let mut encoded = format!("tree {TREE}\n{people}encoding ISO-8859-1\n\n").into_bytes();
    encoded.extend_from_slice(b"caf\xe9\n");
    type Expected = Result<CommitDetails, VcsError>;
    type OkRow<'a> = (&'a str, Vec<u8>, String, Vec<u8>, CommitDetails);
    type LogRow<'a> = (&'a str, Vec<u8>, Result<Vec<u8>, VcsError>, Expected);
    let ok_rows: Vec<OkRow<'_>> = vec![
        ("root", batch("commit", root.as_bytes()), ID.into(), log_with(b"root\n"), details(&[], "root\n")),
        ("no blank line", batch("commit", format!("tree {TREE}\n{people}").as_bytes()), ID.into(), log_with(b"artifact\n"), details(&[], "")),
        ("headers-only with encoding UTF-8", batch("commit", format!("tree {TREE}\n{people}encoding UTF-8\n").as_bytes()),
            ID.into(), log_with(b"ncoding UTF-8\n"), details(&[], "")),
        ("headers-only with encoding ISO-8859-1", batch("commit", format!("tree {TREE}\n{people}encoding ISO-8859-1\n").as_bytes()),
            ID.into(), log_with(b"ncoding ISO-8859-1\n"), details(&[], "")),
        ("uppercase id given, git answers in lowercase", lower_header, lower.to_uppercase(), log_with(b"root\n"), details(&[], "root\n")),
        ("two parents, multi-line message, trailing newlines kept", batch("commit", merge.as_bytes()),
            ID.into(), log_with(b"merge\n\nsecond line\n\n"), details(&[P1, P2], "merge\n\nsecond line\n\n")),
        ("gpgsig continuation lines skipped", batch("commit", signed.as_bytes()), ID.into(), log_with(b"signed"), details(&[P1], "signed")),
        ("encoding uses log body", batch("commit", &encoded), ID.into(), log_with("café\n".as_bytes()), details(&[], "café\n")),
        ("no encoding uses stored bytes", batch("commit", format!("tree {TREE}\n{people}\na\0b\n").as_bytes()),
            ID.into(), log_with(b"a"), details(&[], "a\0b\n")),
        ("utf8 encoding uses stored bytes", batch("commit", format!("tree {TREE}\n{people}encoding utf8\n\na\0b\n").as_bytes()),
            ID.into(), log_with(b"a"), details(&[], "a\0b\n")),
        ("continuation is not an encoding header", batch("commit", format!("tree {TREE}\n{people}gpgsig x\n encoding UTF-8\n\nstored\n").as_bytes()),
            ID.into(), log_with(b"different\n"), details(&[], "stored\n")),
    ];
    let mut failures = Vec::new();
    for (label, stdout, asked, answer, expected) in ok_rows {
        let actual = parse_commit_details(&stdout, &Revision(asked), || Ok(answer));
        if actual != Ok(expected.clone()) { failures.push(format!("{label}: got {actual:?}, expected {expected:?}")); }
    }

    let gate_rows: [(&str, Vec<u8>, Result<CommitDetails, VcsError>); 11] = [
        ("missing", format!("{ID} missing\n").into_bytes(), failed("not a commit")),
        ("tree type", batch("tree", b"100644 f\0abc"), failed("not a commit")),
        ("tag type", batch("tag", b"object x\n"), failed("not a commit")),
        ("other id in header", format!("{P1} commit 1\nx\n").into_bytes(), failed("unexpected cat-file answer")),
        ("object shorter than its size", format!("{ID} commit 99\nx\n").into_bytes(), failed("unexpected cat-file answer")),
        ("no tree", batch("commit", format!("{people}\nm\n").as_bytes()), failed("commit has no tree")),
        ("no author", batch("commit", format!("tree {TREE}\ncommitter C <c@x> 1 +0000\n\nm\n").as_bytes()), failed("commit has no author")),
        ("no committer", batch("commit", format!("tree {TREE}\nauthor A <a@x> 1 +0000\n\nm\n").as_bytes()), failed("commit has no committer")),
        ("unterminated header", batch("commit", format!("tree {TREE}\n{people}encoding UTF-8").as_bytes()), failed("commit header is not terminated")),
        ("short tree id", batch("commit", format!("tree abcd\n{people}\nm\n").as_bytes()), failed("malformed tree line")),
        ("short parent id", batch("commit", format!("tree {TREE}\nparent abcd\n{people}\nm\n").as_bytes()), failed("malformed parent line")),
    ];
    for (label, stdout, expected) in gate_rows {
        let actual = parse_commit_details(&stdout, &Revision(ID.into()), || panic!("{label}: log called"));
        if actual != expected { failures.push(format!("{label}: got {actual:?}, expected {expected:?}")); }
    }

    let log_rows: Vec<LogRow<'_>> = vec![
        ("too few log lines", batch("commit", root.as_bytes()), Ok(b"A\na\nd\nC\nc\nd\n".to_vec()), failed("unexpected log answer")),
        ("nonempty seventh log line", batch("commit", root.as_bytes()), Ok(b"A\na\nd\nC\nc\nd\nnot blank\nbody".to_vec()), failed("unexpected log answer")),
        ("log error passed through", batch("commit", root.as_bytes()), Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
        ("non-UTF-8 author in log", batch("commit", root.as_bytes()), Ok(b"\xff\na\nd\nC\nc\nd\n\nbody".to_vec()), failed("author is not UTF-8")),
        ("non-UTF-8 committer in log", batch("commit", root.as_bytes()), Ok(b"A\na\nd\nC\n\xff\nd\n\nbody".to_vec()), failed("committer is not UTF-8")),
        ("encoded message holds NUL", batch("commit", format!("tree {TREE}\n{people}encoding ISO-8859-1\n\nlead\0tail\n").as_bytes()),
            Ok(log_with(b"lead")), failed("commit message holds a NUL byte")),
        ("non-UTF-8 encoded log body", batch("commit", &encoded), Ok(log_with(b"caf\xe9\n")), failed("commit message is not UTF-8")),
        ("non-UTF-8 stored message", batch("commit", &bad_message), Ok(log_with(b"valid\n")), failed("commit message is not UTF-8")),
    ];
    for (label, stdout, answer, expected) in log_rows {
        assert_eq!(parse_commit_details(&stdout, &Revision(ID.into()), || answer), expected, "{label}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
