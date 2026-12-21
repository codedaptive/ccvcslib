// codechi:test zut
use super::lineage_folder;
use super::git_lineage_tests::*;

#[test]
fn requires_folder() {
    for (dir, expected) in [
        ("w", Ok(())),
        ("file", Err(VcsError::NotAWorkingCopy)),
        ("missing", Err(VcsError::NotAWorkingCopy)),
    ] {
        assert_eq!(lineage_folder(&files(), Path::new(dir)), expected, "{dir}");
    }
}
