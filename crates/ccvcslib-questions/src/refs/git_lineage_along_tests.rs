// codechi:test zut
use super::git_lineage_along;
use super::git_lineage_tests::*;
use ccvcslib_data::Lineage;

#[test]
fn reads_named_layers() {
    let dir = Path::new("w");
    let invalid = Err(VcsError::Failed("not a branch name".into()));
    for (folder, name) in [("w", ""), ("w", "-x"), ("w", "a\0b"), ("missing", "-x"), ("file", "")] {
        let run = script(vec![]);
        assert_eq!(git_lineage_along(&run, &files(), Hook, Path::new(folder), &["main", name]), invalid, "{folder}");
        reads(&run, &[]);
    }
    let check = &["check-ref-format", "--branch", "main"][..];
    let resolve = &["rev-parse", "--verify", "--end-of-options", "refs/heads/main^{commit}"][..];
    let run = script(vec![ok("main"), exit(128, "bad")]);
    assert_eq!(git_lineage_along(&run, &files(), Hook, dir, &["main", "bad name"]), invalid);
    reads(&run, &[check, &["check-ref-format", "--branch", "bad name"]]);
    let run = script(vec![ok("main"), head(), exit(128, "missing\nmore\n")]);
    assert_eq!(git_lineage_along(&run, &files(), Hook, dir, &["main"]),
        Err(VcsError::Failed(VcsFailure::new("missing", Some(128)))));
    reads(&run, &[check, STATUS, resolve]);
    let run = script(vec![ok("main"), head(), ok(A), ok(A), ok("")]);
    let Lineage::Layers(layers) = git_lineage_along(&run, &files(), Hook, dir, &["main"]).unwrap() else { panic!() };
    assert_eq!(layers.iter().map(|l| l.branch.as_deref()).collect::<Vec<_>>(), [Some("main"), Some("topic")]);
    reads(&run, &[check, STATUS, resolve, BASE, DIFF]);
    let run = script(vec![]);
    assert_eq!(git_lineage_along(&run, &files(), Hook, Path::new("file"), &["main"]), Err(VcsError::NotAWorkingCopy));
    reads(&run, &[]);
    let run = script(vec![ok("# branch.oid (initial)\0# branch.head main\0")]);
    assert_eq!(git_lineage_along(&run, &files(), Hook, dir, &[]), Err(VcsError::Failed("no commit".into())));
    reads(&run, &[STATUS]);
}
