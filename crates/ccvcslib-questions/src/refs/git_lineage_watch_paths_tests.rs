// codechi:test zut
use super::git_lineage_watch_paths;
use super::git_lineage_tests::*;
use std::path::PathBuf;

#[test]
fn watches_lineage() {
    let dir = Path::new("w");
    let run = script(vec![GitReply::NotAWorkingCopy]);
    assert_eq!(git_lineage_watch_paths(&run, &files(), Hook, dir), Ok(vec![]));
    reads(&run, &[TOPLEVEL]);
    let run = script(vec![ok("w\n"), ok(&format!("worktree w\0HEAD {B}\0branch refs/tags/invalid\0\0"))]);
    assert!(matches!(git_lineage_watch_paths(&run, &files(), Hook, dir), Err(VcsError::Failed(_))));
    reads(&run, &[TOPLEVEL, WORKTREES]);
    let text = |s: &str| File(s.as_bytes().to_vec());
    let config = "w/.git/config";
    let local = "w/.git/config.worktree";
    let own = "w/.git/refs/heads/topic";
    let main = "w/.git/refs/heads/main";
    let packed = "w/.git/packed-refs";
    let list = "w/.git/reftable/tables.list";
    for (storage, extra, expected) in [
        ("", vec![("w/.git/HEAD", text("ref: refs/heads/topic")), (own, text(B)), (main, text(A)),
            (packed, text("")), (local, text(""))], vec!["w/.git/HEAD", own, packed, config, local, main]),
        ("[extensions]\nrefStorage = reftable", vec![(list, text(""))], vec![list, config]),
    ] {
        let mut tree = vec![("w".into(), Folder(vec![])), ("w/.git".into(), Folder(vec![])), (config.into(), text(storage))];
        tree.extend(extra.into_iter().map(|(p, e)| (PathBuf::from(p), e)));
        let files = ScriptedGitFiles::new(tree, None);
        let run = script(vec![ok("w\n"), head("w"), ok("ccvcslib.trunk\nmain\0"), ok(&format!("{A} refs/heads/main\n"))]);
        assert_eq!(git_lineage_watch_paths(&run, &files, Hook, dir), Ok(expected.into_iter().map(PathBuf::from).collect()));
        reads(&run, if storage.is_empty() { &[TOPLEVEL, WORKTREES, CONFIG, MAIN] } else { &[TOPLEVEL, WORKTREES] });
    }
    let heads = "w/.git/refs/heads";
    let zone = "w/.git/refs/heads/parent";
    let upstream = "w/.git/refs/heads/upstream";
    let other = "w/.git/refs/heads/other";
    let settings = "branch.topic.ccvcslibparent\nparent\0branch.topic.remote\n.\0branch.topic.merge\nrefs/heads/upstream\0\
        ccvcslib.trunk\nmain\0branch.parent.ccvcslibparent\nzone/x\0branch.parent.remote\n.\0branch.parent.merge\nrefs/heads/other\0";
    for (extra, replies, calls, expected) in [
        (vec![(heads, Folder(vec![]))], vec![ok("w\n"), unborn("topic"), exit(1, "")],
            vec![TOPLEVEL, WORKTREES, CONFIG], vec!["w/.git/HEAD", heads]),
        (vec![(own, text(B)), (zone, text(A)), (upstream, text(B)), (main, text(A)), (other, text(A)),
            (heads, Folder(vec![])), (packed, text(""))],
            vec![ok("w\n"), head("w"), ok(settings), ok(&format!("{A} refs/heads/parent\n")),
                exit(128, "fatal: 'refs/heads/zone/x' - not a valid ref\n"), ok(&format!("{A} refs/heads/other\n")),
                ok(&format!("{A} refs/heads/main\n"))],
            vec![TOPLEVEL, WORKTREES, CONFIG, &["show-ref", "--verify", "--end-of-options", "refs/heads/parent"],
                &["show-ref", "--verify", "--end-of-options", "refs/heads/zone/x"],
                &["show-ref", "--verify", "--end-of-options", "refs/heads/other"], MAIN],
            vec!["w/.git/HEAD", own, packed, zone, upstream, main, heads, other]),
    ] {
        let mut tree = vec![("w".into(), Folder(vec![])), ("w/.git".into(), Folder(vec![])),
            ("w/.git/HEAD".into(), text("ref: refs/heads/topic"))];
        tree.extend(extra.into_iter().map(|(p, e)| (PathBuf::from(p), e)));
        let run = script(replies);
        let files = ScriptedGitFiles::new(tree, None);
        assert_eq!(git_lineage_watch_paths(&run, &files, Hook, dir), Ok(expected.into_iter().map(PathBuf::from).collect()));
        reads(&run, &calls);
    }
    let files = ScriptedGitFiles::new(vec![("w".into(), Folder(vec![])), ("repo/.git".into(), Folder(vec![])),
        ("repo/.git/HEAD".into(), text("ref: refs/heads/topic")), ("repo/.git/refs/heads/topic".into(), text(B))], None);
    let run = script(vec![ok("repo\n"), head("repo"), ok("repo\n"), exit(1, "")]);
    assert_eq!(git_lineage_watch_paths(&run, &files, Hook, dir),
        Ok(vec!["repo/.git/HEAD".into(), "repo/.git/refs/heads/topic".into()]));
    reads(&run, &[TOPLEVEL, WORKTREES, TOPLEVEL, CONFIG]);
}
