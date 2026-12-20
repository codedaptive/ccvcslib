// codechi:test zut
use crate::read_gpgsign::read_gpgsign;
use ccvcslib_data::{VcsError, VcsFailure};

#[test]
fn reads_one_boolean_record() {
    let failed = |text: &str| Err(VcsError::Failed(VcsFailure::from(text)));
    let rows: [(&str, &[u8], Result<bool, VcsError>); 6] = [
        ("true", b"true\0", Ok(true)),
        ("false", b"false\0", Ok(false)),
        ("empty", b"", failed("commit.gpgsign record not readable: \"\"")),
        ("true without NUL", b"true", failed("commit.gpgsign record not readable: \"true\"")),
        ("not a boolean", b"yes\0", failed("commit.gpgsign record not readable: \"yes\\0\"")),
        ("two records", b"true\0false\0", failed("commit.gpgsign record not readable: \"true\\0false\\0\"")),
    ];
    for (label, out, expected) in rows {
        assert_eq!(read_gpgsign(out), expected, "{label}");
    }
}
