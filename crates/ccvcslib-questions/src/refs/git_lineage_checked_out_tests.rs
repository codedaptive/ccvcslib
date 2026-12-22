// codechi:test zut
use super::git_lineage_checked_out;
use super::git_lineage_tests::*;

#[test]
fn reads_checkout() {
    for dir in ["missing", "file"] {
        let run = script(vec![]);
        assert_eq!(git_lineage_checked_out(&run, &files(), Hook, Path::new(dir)), Err(VcsError::NotAWorkingCopy));
        reads(&run, &[]);
    }
    for (reply, expected) in [
        (exit(128, "fatal: not a git repository"), None),
        (ok("# branch.oid (initial)\0# branch.head topic\0"), Some((Some("topic".into()), None))),
        (ok(&format!("# branch.oid {A}\0# branch.head (detached)\0")), Some((None, Some(Revision(A.into()))))),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_lineage_checked_out(&run, &files(), Hook, Path::new("w")), Ok(expected));
        reads(&run, &[STATUS]);
    }
}
