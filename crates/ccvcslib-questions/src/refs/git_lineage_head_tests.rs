// codechi:test zut
use super::git_lineage_head;
use super::git_lineage_tests::*;

#[test]
fn reads_head() {
    for (reply, expected) in [
        (head(), Ok(Some((Some("topic".into()), Revision(B.into()))))),
        (ok(&format!("# branch.oid {A}\0# branch.head (detached)\0")), Ok(Some((None, Revision(A.into()))))),
        (ok("# branch.oid (initial)\0# branch.head x\0"), Err(VcsError::Failed("no commit".into()))),
        (exit(128, "fatal: not a git repository"), Ok(None)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_lineage_head(&run, &files(), Hook, Path::new("w")), expected);
        reads(&run, &[STATUS]);
    }
}
