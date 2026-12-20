// codechi:test zut
use crate::reftable_refs::reftable_refs;
use ccvcslib_data::VcsError;
use std::path::Path;

#[test]
fn reftable_refs_reads_extensions_ref_storage() {
    let path = Path::new("/repo/.git/config");
    let rows: [(&str, &[u8], Result<bool, &str>); 8] = [
        ("empty config", b"", Ok(false)),
        ("no extensions section", b"[core]\n\tbare = false\n", Ok(false)),
        ("files", b"[extensions]\n\trefStorage = files\n", Ok(false)),
        ("reftable", b"[core]\n\tbare = false\n[extensions]\n\trefStorage = reftable\n", Ok(true)),
        ("key case-insensitive", b"[Extensions]\nREFSTORAGE=reftable\n", Ok(true)),
        ("last one wins", b"[extensions]\n\trefStorage = reftable\n[extensions]\n\trefStorage = files\n", Ok(false)),
        ("unknown value", b"[extensions]\n\trefStorage = lmdb\n", Err("lmdb")),
        ("not UTF-8", b"[extensions]\n\trefStorage = reftable\n\xff\n", Err("/repo/.git/config")),
    ];
    for (case, config, expected) in rows {
        match (reftable_refs(config, path), expected) {
            (Ok(got), Ok(want)) => assert_eq!(got, want, "{case}"),
            (Err(VcsError::Failed(failure)), Err(named)) => {
                assert!(failure.message.contains(named), "{case}: {}", failure.message)
            }
            (got, _) => panic!("{case}: expected {expected:?}, got {got:?}"),
        }
    }
}
