// codechi:test zut
use crate::repository_hash_length::repository_hash_length;

#[test]
fn repository_hash_length_reads_extensions_object_format() {
    let rows: [(&str, &[u8], Option<usize>); 13] = [
        ("empty config", b"", Some(20)),
        ("no extensions section", b"[core]\n\tbare = false\n", Some(20)),
        ("sha256", b"[core]\n\tbare = false\n[extensions]\n\tobjectFormat = sha256\n", Some(32)),
        ("sha1", b"[extensions]\n\tobjectformat = sha1\n", Some(20)),
        ("section and key case-insensitive", b"[Extensions]\nOBJECTFORMAT=sha256\n", Some(32)),
        ("double-quoted value", b"[extensions]\n\tobjectFormat = \"sha256\"\n", Some(32)),
        ("comment after the value", b"[extensions]\n\tobjectFormat = sha256 ; set by init\n", Some(32)),
        ("commented-out line", b"[extensions]\n# objectFormat = sha256\n", Some(20)),
        ("subsection is not the section", b"[extensions \"x\"]\n\tobjectFormat = sha256\n", Some(20)),
        ("other section's key", b"[core]\n\tobjectFormat = sha256\n", Some(20)),
        ("last one wins", b"[extensions]\n\tobjectFormat = sha256\n[extensions]\n\tobjectFormat = sha1\n", Some(20)),
        ("unknown format", b"[extensions]\n\tobjectFormat = md5\n", None),
        ("not UTF-8", b"[extensions]\n\tobjectFormat = sha256\n\xff\n", None),
    ];
    for (case, config, expected) in rows {
        assert_eq!(repository_hash_length(config), expected, "{case}");
    }
}
