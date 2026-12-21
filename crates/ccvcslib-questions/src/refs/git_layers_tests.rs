// codechi:test zut
use super::git_layers;
use super::git_lineage_tests::*;
use ccvcslib_data::{Layer, LayerChange, LayerChangeKind};

#[test]
fn compares_tips() {
    let chain = |a: &str, b: &str| vec![(Some("main".into()), Revision(a.into())), (None, Revision(b.into()))];
    for bad in [chain("abc", B), chain(A, "abc")] {
        let run = script(vec![]);
        assert_eq!(git_layers(&run, Hook, Path::new("w"), bad), Err(VcsError::Failed("not a revision id".into())));
        reads(&run, &[]);
    }
    let run = script(vec![exit(1, ""), ok(&format!(":100644 100644 {A} {B} M\0file\0"))]);
    assert_eq!(git_layers(&run, Hook, Path::new("w"), chain(A, B)), Ok(vec![
        Layer { branch: Some("main".into()), commit: Revision(A.into()), base: None, changes: vec![] },
        Layer { branch: None, commit: Revision(B.into()), base: None, changes: vec![
            LayerChange { path: "file".into(), kind: LayerChangeKind::Modified, blob: Some(Revision(B.into())) },
        ] },
    ]));
    reads(&run, &[BASE, DIFF]);
}
