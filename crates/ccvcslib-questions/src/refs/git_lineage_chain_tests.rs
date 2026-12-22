// codechi:test zut
use super::git_lineage_chain;
use super::git_lineage_tests::*;

#[test]
fn reads_candidates() {
    let run = script(vec![exit(128, "fatal: 'refs/heads/missing' - not a valid ref\n")]);
    assert_eq!(git_lineage_chain(&run, Hook, Path::new("w"),
        b"branch.topic.remote\n.\0branch.topic.merge\nrefs/heads/missing\0", Some("topic")), Ok(vec![]));
    reads(&run, &[&["show-ref", "--verify", "--end-of-options", "refs/heads/missing"]]);
    let config = b"branch.topic.ccvcslibparent\ngone\0branch.topic.remote\n.\0branch.topic.merge\nrefs/heads/zone\0\
        ccvcslib.trunk\nmain\0branch.main.ccvcslibparent\ntopic\0";
    let run = script(vec![exit(128, "fatal: 'refs/heads/gone' - not a valid ref\n"),
        ok(&format!("{B} refs/heads/zone\n")), ok(&format!("{A} refs/heads/main\n")),
        ok(&format!("{B} refs/heads/topic\n"))]);
    assert_eq!(git_lineage_chain(&run, Hook, Path::new("w"), config, Some("topic")),
        Ok(vec![("zone".into(), Revision(B.into())), ("main".into(), Revision(A.into()))]));
    reads(&run, &[
        &["show-ref", "--verify", "--end-of-options", "refs/heads/gone"],
        &["show-ref", "--verify", "--end-of-options", "refs/heads/zone"], MAIN,
        &["show-ref", "--verify", "--end-of-options", "refs/heads/topic"],
    ]);
    let cycle = b"branch.own.ccvcslibparent\nB\0branch.B.ccvcslibparent\nC\0branch.C.ccvcslibparent\nB\0";
    let run = script(vec![ok(&format!("{B} refs/heads/B\n")), ok(&format!("{A} refs/heads/C\n")),
        ok(&format!("{B} refs/heads/B\n"))]);
    assert_eq!(git_lineage_chain(&run, Hook, Path::new("w"), cycle, Some("own")),
        Ok(vec![("B".into(), Revision(B.into())), ("C".into(), Revision(A.into()))]));
    let b = &["show-ref", "--verify", "--end-of-options", "refs/heads/B"][..];
    reads(&run, &[b, &["show-ref", "--verify", "--end-of-options", "refs/heads/C"], b]);
}
