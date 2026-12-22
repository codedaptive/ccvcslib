// codechi:test zut
use super::lineage_config_records::lineage_config_records;

#[test]
fn lineage_records_keep_valid_pairs() {
    for (config, expected) in [
        (&b""[..], vec![]),
        (b"a\n1\0b\nx\ny\0c\n\0", vec![("a", "1"), ("b", "x\ny"), ("c", "")]),
        (b"a\n\xff\0b\n2\0", vec![("b", "2")]),
        (b"a\0b\n2\0", vec![("b", "2")]),
    ] {
        assert_eq!(lineage_config_records(config), expected, "{config:?}");
    }
}
