// codechi:test zut
use crate::has_signature_header::has_signature_header;
use ccvcslib_data::VcsError;

const TREE: &str = "tree aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";

#[test]
fn has_signature_header_finds_only_a_gpgsig_header() {
    let rows: Vec<(&str, String, Result<bool, VcsError>)> = vec![
        ("no signature", format!("{TREE}author a <a> 1 +0000\n\nmessage\n"), Ok(false)),
        ("gpgsig", format!("{TREE}gpgsig -----BEGIN SSH SIGNATURE-----\n x\n -----END SSH-----\n\nm\n"), Ok(true)),
        ("gpgsig-sha256", format!("{TREE}gpgsig-sha256 -----BEGIN PGP SIGNATURE-----\n x\n\nm\n"), Ok(true)),
        ("gpgsig only in the message", format!("{TREE}author a <a> 1 +0000\n\ngpgsig x\n"), Ok(false)),
        ("a gpgsigx key", format!("{TREE}gpgsigx x\n\nm\n"), Ok(false)),
        ("a continuation line", format!("{TREE}mergetag object b\n gpgsig x\n\nm\n"), Ok(false)),
        ("headers with no blank line", format!("{TREE}gpgsig x\n"), Ok(true)),
        ("unterminated headers", format!("{TREE}gpgsig x"), Err(VcsError::Failed("commit header is not terminated".into()))),
        ("a bare gpgsig key", format!("{TREE}gpgsig\n\nm\n"), Ok(true)),
    ];
    for (name, object, expected) in rows {
        assert_eq!(has_signature_header(object.as_bytes()), expected, "{name}");
    }
}
