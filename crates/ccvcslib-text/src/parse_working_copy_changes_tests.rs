// codechi:test zut
use crate::parse_working_copy_changes::parse_working_copy_changes;
use ccvcslib_data::{VcsError, WorkingCopyChanges};
use std::path::PathBuf;

const A: &str = "d00491fd7e5bb6fa28c517a0bb32b8b506539d4d";
const Z: &str = "0000000000000000000000000000000000000000";

/// One case: its name, the status output, and the answer expected.
type Row = (&'static str, String, Result<WorkingCopyChanges, VcsError>);

fn paths(items: &[&str]) -> Vec<PathBuf> {
    items.iter().map(PathBuf::from).collect()
}

fn failed(message: &str) -> Result<WorkingCopyChanges, VcsError> {
    Err(VcsError::Failed(message.into()))
}

#[test]
fn parse_working_copy_changes_sorts_each_record_by_kind_in_gits_order() {
    let captured = format!(
        "1 .M N... 100644 100644 100644 {A} {A} README.md\0\
         1 D. N... 100644 000000 000000 {A} {Z} old name.ts\0\
         1 A. N... 000000 100644 100644 {Z} {A} new é.ts\0\
         u UU N... 100644 100644 100644 100644 {A} {A} {A} both.txt\0\
         ? new dir/a.txt\0? new dir/b/c d.txt\0"
    );
    let rows: Vec<Row> = vec![
        (
            "every kind",
            captured,
            Ok(WorkingCopyChanges {
                changed: paths(&["README.md", "old name.ts", "new é.ts"]),
                untracked: paths(&["new dir/a.txt", "new dir/b/c d.txt"]),
                conflicted: paths(&["both.txt"]),
            }),
        ),
        ("clean", String::new(), Ok(WorkingCopyChanges::default())),
        (
            "a line break in a path",
            "? a\nb\0".to_string(),
            Ok(WorkingCopyChanges { untracked: paths(&["a\nb"]), ..WorkingCopyChanges::default() }),
        ),
        ("an ignored record", "! x.log\0".to_string(), failed("not a status record: \"! x.log\"")),
        (
            "a rename record",
            format!("2 R. N... 100644 100644 100644 {A} {A} R100 new\0old\0"),
            failed(&format!("not a status record: \"2 R. N... 100644 100644 100644 {A} {A} R100 new\"")),
        ),
        ("a header", "# branch.oid (initial)\0".to_string(), failed("not a status record: \"# branch.oid (initial)\"")),
        ("too few fields", "1 .M N... 100644 mod\0".to_string(), failed("not a status record: \"1 .M N... 100644 mod\"")),
        ("an empty path", "? \0".to_string(), failed("not a status record: \"? \"")),
        ("no space after the tag", "?untr\0".to_string(), failed("not a status record: \"?untr\"")),
    ];
    for (case, status, expected) in rows {
        assert_eq!(parse_working_copy_changes(status.as_bytes()), expected, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn parse_working_copy_changes_keeps_a_non_utf8_path_as_its_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let answer = parse_working_copy_changes(b"? caf\xe9\0").expect("an answer");
    assert_eq!(answer.untracked, vec![PathBuf::from(std::ffi::OsStr::from_bytes(b"caf\xe9"))]);
}
