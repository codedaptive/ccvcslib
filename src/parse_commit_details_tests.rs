use crate::parse_commit_details::parse_commit_details;
use crate::{CommitDetails, Person, Revision, VcsError};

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
    let root = format!("tree {TREE}\n{people}\nroot\n");
    let merge = format!("tree {TREE}\nparent {P1}\nparent {P2}\n{people}\nmerge\n\nsecond line\n\n");
    let signed = format!(
        "tree {TREE}\nparent {P1}\n{people}encoding UTF-8\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n parent {P2}\n \
         tree {P2}\n -----END PGP SIGNATURE-----\n\nsigned"
    );
    let odd_people = format!("tree {TREE}\nauthor  <> 0 +0000\ncommitter Odd <Name <x> 1 -0100\n\n");
    let lower = "abcdef0123456789abcdef0123456789abcdef01";
    let mut lower_header = format!("{lower} commit {}\n", root.len()).into_bytes();
    lower_header.extend_from_slice(root.as_bytes());
    let ok_rows: [(&str, Vec<u8>, String, CommitDetails); 5] = [
        ("root", batch("commit", root.as_bytes()), ID.into(), details(&[], "root\n")),
        ("uppercase id given, git answers in lowercase", lower_header, lower.to_uppercase(), details(&[], "root\n")),
        ("two parents, multi-line message, trailing newlines kept", batch("commit", merge.as_bytes()),
            ID.into(), details(&[P1, P2], "merge\n\nsecond line\n\n")),
        ("gpgsig continuation lines skipped", batch("commit", signed.as_bytes()), ID.into(),
            details(&[P1], "signed")),
        ("empty name and email, email ends at first >", batch("commit", odd_people.as_bytes()), ID.into(),
            CommitDetails {
            author: person("", "", "0 +0000"),
            committer: person("Odd", "Name <x", "1 -0100"),
            ..details(&[], "")
        }),
    ];
    for (label, stdout, asked, expected) in ok_rows {
        assert_eq!(parse_commit_details(&stdout, &Revision(asked)), Ok(expected), "{label}");
    }

    let failed = |message: &str| Err(VcsError::Failed(message.into()));
    let mut bad_message = format!("tree {TREE}\n{people}\n").into_bytes();
    bad_message.extend_from_slice(b"bad \xff\n");
    let mut bad_name = format!("tree {TREE}\n").into_bytes();
    bad_name.extend_from_slice(b"author \xff <a@x> 1 +0000\ncommitter C <c@x> 1 +0000\n\nm\n");
    let fail_rows: [(&str, Vec<u8>, Result<CommitDetails, VcsError>); 16] = [
        ("missing", format!("{ID} missing\n").into_bytes(), failed("not a commit")),
        ("tree type", batch("tree", b"100644 f\0abc"), failed("not a commit")),
        ("tag type", batch("tag", b"object x\n"), failed("not a commit")),
        ("other id in header", format!("{P1} commit 1\nx\n").into_bytes(), failed("unexpected cat-file answer")),
        ("object shorter than its size", format!("{ID} commit 99\nx\n").into_bytes(), failed("unexpected cat-file answer")),
        ("no tree", batch("commit", format!("{people}\nm\n").as_bytes()), failed("commit has no tree")),
        ("no author", batch("commit", format!("tree {TREE}\ncommitter C <c@x> 1 +0000\n\nm\n").as_bytes()),
            failed("commit has no author")),
        ("no committer", batch("commit", format!("tree {TREE}\nauthor A <a@x> 1 +0000\n\nm\n").as_bytes()),
            failed("commit has no committer")),
        ("no blank line", batch("commit", format!("tree {TREE}\n{people}").as_bytes()), failed("commit has no message")),
        ("short tree id", batch("commit", format!("tree abcd\n{people}\nm\n").as_bytes()), failed("malformed tree line")),
        ("short parent id", batch("commit", format!("tree {TREE}\nparent abcd\n{people}\nm\n").as_bytes()),
            failed("malformed parent line")),
        ("person without email", batch("commit", format!("tree {TREE}\nauthor A 1 +0000\ncommitter C <c@x> 1 +0000\n\nm\n").as_bytes()),
            failed("malformed author line")),
        ("person without space before <", batch("commit", format!("tree {TREE}\nauthor A <a@x> 1 +0000\ncommitter C<c@x> 1 +0000\n\nm\n").as_bytes()),
            failed("malformed committer line")),
        ("person without date", batch("commit", format!("tree {TREE}\nauthor A <a@x>\ncommitter C <c@x> 1 +0000\n\nm\n").as_bytes()),
            failed("malformed author line")),
        ("non-UTF-8 message", batch("commit", &bad_message), failed("commit message is not UTF-8")),
        ("non-UTF-8 name", batch("commit", &bad_name), failed("author is not UTF-8")),
    ];
    for (label, stdout, expected) in fail_rows {
        assert_eq!(parse_commit_details(&stdout, &Revision(ID.into())), expected, "{label}");
    }
}
