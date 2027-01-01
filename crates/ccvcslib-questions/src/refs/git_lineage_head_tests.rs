// codechi:test zut
use super::git_lineage_head;
use super::git_lineage_tests::*;

#[test]
fn reads_head() {
    let dir = Path::new("w");
    for (reply, expected) in [
        (head("w"), Ok(Some((Some("topic".into()), Revision(B.into()))))),
        (detached(), Ok(Some((None, Revision(A.into()))))),
        (unborn("x"), Err(VcsError::Failed("no commit".into()))),
    ] {
        let run = script(vec![ok("w\n"), reply]);
        assert_eq!(git_lineage_head(&run, &files(), Hook, dir), expected);
        reads(&run, &[TOPLEVEL, WORKTREES]);
    }
    let run = script(vec![exit(128, "fatal: not a git repository")]);
    assert_eq!(git_lineage_head(&run, &files(), Hook, dir), Ok(None));
    reads(&run, &[TOPLEVEL]);
}
