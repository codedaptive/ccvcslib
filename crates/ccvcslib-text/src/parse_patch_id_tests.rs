// codechi:test zut
use super::parse_patch_id::parse_patch_id;
use ccvcslib_data::VcsError;

#[test]
fn parse_patch_id_answers_the_first_field_when_it_is_a_full_id() {
    let sha1 = "58d324361a1a4d26e7fc3dbfdf86c1df03854277";
    let sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    for (label, text, expected) in [
        ("blank", "", None),
        ("whitespace only", " \n\t\n", None),
        ("sha1 line", "58d324361a1a4d26e7fc3dbfdf86c1df03854277 4b2e55dc41136ac21a947b5a7e3368b33970c3fd\n", Some(sha1)),
        ("sha1 alone", "58d324361a1a4d26e7fc3dbfdf86c1df03854277", Some(sha1)),
        (
            "sha256 line",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef \
             fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210\n",
            Some(sha256),
        ),
    ] {
        assert_eq!(parse_patch_id(text), Ok(expected.map(str::to_string)), "{label}");
    }
}

#[test]
fn parse_patch_id_refuses_a_first_field_that_is_not_a_full_id() {
    for (label, text) in [
        ("abbreviated", "58d3243 4b2e55dc41136ac21a947b5a7e3368b33970c3fd\n"),
        ("41 digits", "58d324361a1a4d26e7fc3dbfdf86c1df038542770 x\n"),
        ("not hex", "zzd324361a1a4d26e7fc3dbfdf86c1df03854277 x\n"),
        ("a message", "fatal: something broke\n"),
    ] {
        assert!(matches!(parse_patch_id(text), Err(VcsError::Failed(_))), "{label}");
    }
}
