// codechi:test zut
use crate::listed_blob_ids::listed_blob_ids;
use ccvcslib_data::VcsError;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const C: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

#[test]
fn listed_blob_ids_reads_the_blob_ids() {
    let two = format!("100644 blob {A}\ta\x00100755 blob {B}\td/b\x00");
    let gitlink = format!("160000 commit {C}\tsub\x00100644 blob {A}\ta\x00");
    let repeated = format!("100644 blob {B}\tx\x00100644 blob {A}\ty\x00100644 blob {B}\tz\x00");
    let rows: [(&[u8], Vec<&str>); 4] = [
        (b"", vec![]),
        (two.as_bytes(), vec![A, B]),
        (gitlink.as_bytes(), vec![A]),
        (repeated.as_bytes(), vec![B, A]),
    ];
    for (stdout, expected) in rows {
        let expected: Vec<String> = expected.into_iter().map(String::from).collect();
        assert_eq!(listed_blob_ids(stdout), Ok(expected), "{:?}", String::from_utf8_lossy(stdout));
    }
    let refused = format!("100644 blob {A}\ta\x00100644 blob abcd file\x00");
    assert_eq!(
        listed_blob_ids(refused.as_bytes()),
        Err(VcsError::Failed("ls-tree record \"100644 blob abcd file\"".into()))
    );
}
