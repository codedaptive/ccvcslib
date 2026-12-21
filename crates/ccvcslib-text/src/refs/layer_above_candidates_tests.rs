// codechi:test zut
use super::layer_above_candidates;

#[test]
fn lineage_candidates_follow_precedence() {
    let all = b"branch.a.b.ccvcslibparent\np\0branch.a.b.remote\n.\0branch.a.b.merge\nrefs/heads/u.v\0ccvcslib.trunk\nt\0";
    for (config, branch, expected) in [
        (&all[..], Some("a.b"), vec!["p", "u.v", "t"]),
        (all, Some("a"), vec!["t"]),
        (all, Some("t"), vec![]),
        (all, None, vec!["t"]),
        (b"", Some("a"), vec![]),
        (b"branch.a.remote\norigin\0branch.a.merge\nrefs/heads/p\0", Some("a"), vec![]),
        (b"branch.a.remote\n.\0branch.a.merge\nrefs/tags/p\0", Some("a"), vec![]),
        (b"branch.a.merge\nrefs/heads/p\0", Some("a"), vec![]),
        (b"branch.a.remote\n.\0", Some("a"), vec![]),
        (b"branch.a.ccvcslibparent\n\0branch.a.remote\n.\0branch.a.merge\nrefs/heads/\0", Some("a"), vec![]),
        (b"branch.a.ccvcslibparent\np\0branch.a.remote\n.\0branch.a.merge\nrefs/heads/p\0ccvcslib.trunk\np\0",
         Some("a"), vec!["p"]),
        (b"branch.a.ccvcslibparent\nx\0branch.a.ccvcslibparent\np\0branch.a.remote\norigin\0branch.a.remote\n.\0\
           branch.a.merge\nrefs/heads/x\0branch.a.merge\nrefs/heads/u\0", Some("a"), vec!["p", "u"]),
    ] {
        assert_eq!(layer_above_candidates(config, branch), expected, "{branch:?} {config:?}");
    }
}
