// codechi:test zut
use crate::parse_revision_lines::parse_revision_lines;
use ccvcslib_data::{Revision, VcsError};

#[test]
fn parse_revision_lines_reads_one_full_id_per_line_or_fails() {
    let sha1 = "a".repeat(40);
    let sha1_b = "0123456789abcdef0123456789abcdef01234567";
    let sha256 = "f".repeat(64);
    for (label, text, expected) in [
        ("no output", String::new(), vec![]),
        ("one line", format!("{sha1}\n"), vec![sha1.clone()]),
        ("order kept", format!("{sha1_b}\n{sha1}\n"), vec![sha1_b.to_string(), sha1.clone()]),
        ("sha256", format!("{sha256}\n"), vec![sha256.clone()]),
        ("last line unterminated", format!("{sha1}\n{sha1_b}"), vec![sha1.clone(), sha1_b.to_string()]),
    ] {
        let expected: Vec<Revision> = expected.into_iter().map(Revision).collect();
        assert_eq!(parse_revision_lines(&text), Ok(expected), "{label}");
    }
    for (label, text) in [
        ("blank line", "\n".to_string()),
        ("abbreviated id", "abcd\n".to_string()),
        ("blank line between ids", format!("{sha1}\n\n{sha1}\n")),
        ("carriage return", format!("{sha1}\r\n")),
        ("boundary marker", format!("-{}\n", "a".repeat(39))),
    ] {
        assert!(matches!(parse_revision_lines(&text), Err(VcsError::Failed(_))), "{label}");
    }
}
