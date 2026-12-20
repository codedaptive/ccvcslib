// codechi:test zut
use crate::parse_commit_signature::parse_commit_signature;
use ccvcslib_data::SignatureVerdict::{
    Bad, CannotCheck, Good, GoodExpiredKey, GoodExpiredSignature, GoodRevokedKey, GoodUnknownValidity, Unsigned,
};
use ccvcslib_data::{CommitSignature, SignatureVerdict, VcsError};

/// A row: its name, the log stdout, git's stderr, what `signed` answers (None: it must not be called), the expected
/// parse.
type Row = (&'static str, &'static [u8], &'static str, Option<bool>, Result<CommitSignature, VcsError>);

const STDERR: &str = "error: gpg.ssh.allowedSignersFile needs to be configured\n";

fn answer(verdict: SignatureVerdict, signer: Option<&str>, key: Option<&str>) -> Result<CommitSignature, VcsError> {
    Ok(CommitSignature { verdict, signer: signer.map(Into::into), key: key.map(Into::into) })
}

fn failed(message: &str) -> Result<CommitSignature, VcsError> {
    Err(VcsError::Failed(message.into()))
}

#[test]
fn parse_commit_signature_reads_the_verdict_signer_and_key() {
    let rows: Vec<Row> = vec![
        ("G", b"G\0a@b\0SHA256:k\n", "", None, answer(Good, Some("a@b"), Some("SHA256:k"))),
        ("B", b"B\0\0\n", "", None, answer(Bad, None, None)),
        ("U", b"U\0\0SHA256:k\n", "", None, answer(GoodUnknownValidity, None, Some("SHA256:k"))),
        ("X", b"X\0\0\n", "", None, answer(GoodExpiredSignature, None, None)),
        ("Y", b"Y\0\0\n", "", None, answer(GoodExpiredKey, None, None)),
        ("R", b"R\0\0\n", "", None, answer(GoodRevokedKey, None, None)),
        ("E carries stderr as written", b"E\0\0\n", STDERR, None, answer(CannotCheck(STDERR.into()), None, None)),
        ("N, signed", b"N\0\0\n", STDERR, Some(true), answer(CannotCheck(STDERR.into()), None, None)),
        ("N, not signed", b"N\0\0\n", STDERR, Some(false), answer(Unsigned, None, None)),
        ("signer present, key empty", b"G\0a@b\0\n", "", None, answer(Good, Some("a@b"), None)),
        ("no trailing newline", b"G\0a@b\0SHA256:k", "", None, answer(Good, Some("a@b"), Some("SHA256:k"))),
        ("two fields", b"G\0a@b\n", "", None, failed("unexpected log answer")),
        ("four fields", b"G\0a\0b\0c\n", "", None, failed("unexpected log answer")),
        ("unknown letter", b"Q\0\0\n", "", None, failed("unknown signature letter Q")),
        ("two letters", b"GG\0\0\n", "", None, failed("unknown signature letter GG")),
        ("signer not UTF-8", b"G\0\xff\0\n", "", None, failed("signature field is not UTF-8")),
        ("key not UTF-8", b"G\0\0\xfe\n", "", None, failed("signature field is not UTF-8")),
    ];
    for (name, stdout, stderr, signed, expected) in rows {
        let answer = parse_commit_signature(stdout, stderr, || match signed {
            Some(signed) => Ok(signed),
            None => panic!("{name}: signed was asked"),
        });
        assert_eq!(answer, expected, "{name}");
    }
}
