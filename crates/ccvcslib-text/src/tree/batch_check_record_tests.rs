use crate::batch_check_record;
use ccvcslib_data::VcsError;

#[test]
fn batch_check_record_reads_exactly_one_nul_terminated_answer() {
    let id = "8baef1b4abc478178b004d62031cf7fe6db6f903";
    let record = |fields: &str| format!("{id} {fields}\0").into_bytes();
    let failed = || Err(VcsError::Failed("cat-file: unreadable record".into()));
    let rows = [
        ("blob", record("blob 5"), Ok(Some(("blob".into(), 5)))),
        ("64 hex", format!("{} commit 27\0", "a".repeat(64)).into_bytes(), Ok(Some(("commit".into(), 27)))),
        ("tree", record("tree 42"), Ok(Some(("tree".into(), 42)))),
        ("submodule", record("submodule"), Ok(Some(("submodule".into(), 0)))),
        ("zero", record("blob 0"), Ok(Some(("blob".into(), 0)))),
        ("space and newline", b"HEAD:a missing\nb missing\0".to_vec(), Ok(None)),
        ("non-UTF-8", b"HEAD:\xff missing\0".to_vec(), Ok(None)),
        ("1500 byte name", format!("{} missing\0", "x".repeat(1500)).into_bytes(), Ok(None)),
        ("empty stdout", vec![], failed()),
        ("no terminator", format!("{id} blob 5").into_bytes(), failed()),
        ("trailing bytes", b"HEAD:a missing\0extra".to_vec(), failed()),
        ("two records", b"HEAD:a missing\0HEAD:b missing\0".to_vec(), failed()),
        ("too few fields", record("blob"), failed()),
        ("too many fields", record("blob 5 6"), failed()),
        ("non-hex id", format!("{} blob 5\0", "g".repeat(40)).into_bytes(), failed()),
        ("short id", b"abc123 blob 5\0".to_vec(), failed()),
        ("empty type", record(" 5"), failed()),
        ("uppercase type", record("Blob 5"), failed()),
        ("empty size", record("blob "), failed()),
        ("non-digit size", record("blob +5"), failed()),
        ("overflow", record("blob 18446744073709551616"), failed()),
    ];
    for (name, stdout, expected) in rows {
        assert_eq!(batch_check_record(&stdout), expected, "{name}");
    }
}
