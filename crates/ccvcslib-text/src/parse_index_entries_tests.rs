// codechi:test zut
use crate::parse_index_entries::parse_index_entries;
use ccvcslib_data::{IndexEntry, Revision, RevisionEntryKind, VcsError};

/// A row: its name, the `ls-files -s -z` output, the expected parse.
type Row = (&'static str, &'static [u8], Result<Vec<IndexEntry>, VcsError>);

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

fn entry(path: &str, kind: RevisionEntryKind, id: &str, stage: u8) -> IndexEntry {
    IndexEntry { path: path.into(), kind, id: Revision(id.into()), stage }
}

fn failed(message: &str) -> Result<Vec<IndexEntry>, VcsError> {
    Err(VcsError::Failed(message.into()))
}

#[test]
fn parse_index_entries_reads_every_entry_and_stage() {
    use RevisionEntryKind::{ExecutableFile, File, Link, NestedRepository};
    let rows: Vec<Row> = vec![
        ("empty output", b"", Ok(vec![])),
        (
            "the four modes, each with its id",
            b"100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 0\tREADME.md\x00\
              100755 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb 0\tbin/run.sh\x00\
              120000 cccccccccccccccccccccccccccccccccccccccc 0\tlink\x00\
              160000 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 0\tnested\x00",
            Ok(vec![
                entry("README.md", File, A, 0),
                entry("bin/run.sh", ExecutableFile, B, 0),
                entry("link", Link, C, 0),
                entry("nested", NestedRepository, A, 0),
            ]),
        ),
        (
            "an unmerged path's stages 1 to 3 in order",
            b"100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 1\tc\x00\
              100644 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb 2\tc\x00\
              100644 cccccccccccccccccccccccccccccccccccccccc 3\tc\x00",
            Ok(vec![entry("c", File, A, 1), entry("c", File, B, 2), entry("c", File, C, 3)]),
        ),
        (
            "a path with a newline and a space kept whole",
            b"100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 0\tmy dir/a\nb\x00",
            Ok(vec![entry("my dir/a\nb", File, A, 0)]),
        ),
        (
            "an unknown mode",
            b"040000 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 0\td\x00",
            failed(&format!("the index record 040000 {A} 0\td has a mode git does not write")),
        ),
        (
            "a stage of 4",
            b"100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 4\tf\x00",
            failed(&format!("the index record 100644 {A} 4\tf has a stage other than 0 to 3")),
        ),
        (
            "a short id fails the whole answer",
            b"100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 0\tok\x00100644 abc123 0\tf\x00",
            failed("the index record 100644 abc123 0\tf does not record a full object id"),
        ),
    ];
    for (name, input, expected) in rows {
        assert_eq!(parse_index_entries(input), expected, "{name}");
    }
}
