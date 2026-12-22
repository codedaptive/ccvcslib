// codechi:test zut
use crate::lineage_trunk;

#[test]
fn lineage_trunk_uses_last_value() {
    for (config, expected) in [
        (&b"branch.a.remote\n.\0"[..], None),
        (b"ccvcslib.trunk\nold\0ccvcslib.trunk\nmain\0", Some("main")),
        (b"ccvcslib.trunk\nold\0ccvcslib.trunk\n\0", None),
    ] {
        assert_eq!(lineage_trunk(config).as_deref(), expected, "{config:?}");
    }
}
