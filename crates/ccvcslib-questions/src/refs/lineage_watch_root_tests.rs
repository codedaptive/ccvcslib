// codechi:test zut
use super::lineage_watch_root;
use super::git_lineage_tests::*;

#[test]
fn resolves_watch_root() {
    for (tree, replies, root, calls) in [
        (vec![("w/.git".into(), Folder(vec![]))], vec![], "w", vec![]),
        (vec![], vec![ok("repo\n")], "repo", vec![TOPLEVEL]),
    ] {
        let run = script(replies);
        let files = ScriptedGitFiles::new(tree, None);
        assert_eq!(lineage_watch_root(&run, &files, Hook, Path::new("w")), Ok(root.into()));
        reads(&run, &calls);
    }
}
