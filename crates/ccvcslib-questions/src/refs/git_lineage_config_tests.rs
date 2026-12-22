// codechi:test zut
use super::git_lineage_config;
use super::git_lineage_tests::*;

#[test]
fn reads_config() {
    for (reply, expected) in [
        (ok("ccvcslib.trunk\nx\0"), Ok(b"ccvcslib.trunk\nx\0".to_vec())),
        (exit(1, ""), Ok(vec![])),
        (exit(1, "invalid"), Err(VcsError::Failed(VcsFailure::new("invalid", Some(1))))),
        (exit(2, ""), Err(VcsError::Failed(VcsFailure::new("", Some(2))))),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_lineage_config(&run, Hook, Path::new("w")), expected);
        reads(&run, &[CONFIG]);
    }
}
