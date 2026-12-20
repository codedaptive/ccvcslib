// codechi:test zut
use crate::extensions_value::extensions_value;

/// A row: case, config, key, expected (Err(()) for any `Utf8Error`).
type Row = (&'static str, &'static [u8], &'static str, Result<Option<&'static str>, ()>);

#[test]
fn extensions_value_reads_the_last_setting_of_a_key() {
    let rows: [Row; 11] = [
        ("not UTF-8", b"[extensions]\n\tobjectFormat = sha256\n\xff\n", "objectformat", Err(())),
        ("absent section", b"[core]\n\tbare = false\n", "objectformat", Ok(None)),
        ("key absent", b"[extensions]\n\trefStorage = reftable\n", "objectformat", Ok(None)),
        ("value", b"[extensions]\n\tobjectFormat = sha256\n", "objectformat", Ok(Some("sha256"))),
        ("quoted", b"[extensions]\n\tobjectFormat = \" sha256 \" ; x\n", "objectformat", Ok(Some("sha256"))),
        ("comment", b"[extensions]\n\tobjectFormat = sha256 # set by init\n", "objectformat", Ok(Some("sha256"))),
        ("subsection ignored", b"[extensions \"x\"]\n\tobjectFormat = sha256\n[extensions.y]\n\tobjectFormat = md5\n", "objectformat", Ok(None)),
        ("case-insensitive section and key", b"[EXTENSIONS]\nObjectFormat=sha256\n", "objectFormat", Ok(Some("sha256"))),
        ("key on the header line", b"[extensions] objectformat = sha256\n", "objectformat", Ok(Some("sha256"))),
        ("last wins", b"[extensions]\n\tobjectFormat = sha256\n[extensions]\n\tobjectFormat = sha1\n", "objectformat", Ok(Some("sha1"))),
        ("second key read on its own", b"[extensions]\n\tobjectFormat = sha256\n\trefStorage = reftable\n", "refstorage", Ok(Some("reftable"))),
    ];
    for (case, config, key, expected) in rows {
        assert_eq!(extensions_value(config, key).map_err(|_| ()), expected, "{case}");
    }
}
