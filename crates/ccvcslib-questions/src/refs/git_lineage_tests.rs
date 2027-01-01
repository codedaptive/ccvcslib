// codechi:test zut
use super::git_lineage;
pub(super) use ccvcslib_data::{GitEnvPolicy::Hook, Revision, VcsError, VcsFailure};
use ccvcslib_data::{Layer, Lineage};
pub(super) use ccvcslib_run_api::{GitReply, ScriptedGitFiles, ScriptedPath::*};
use ccvcslib_run_api::{GitAsked, GitLimit, GitScripted, ScriptedGitRun};
pub(super) use std::path::Path;

pub(super) const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub(super) const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
pub(super) const WORKTREES: &[&str] = &["worktree", "list", "--porcelain", "-z"];
pub(super) const CONFIG: &[&str] = &["config", "-z", "--get-regexp",
    r"^(branch\..*\.(ccvcslibparent|remote|merge)|ccvcslib\.trunk)$"];
pub(super) const TOPLEVEL: &[&str] = &["rev-parse", "--show-toplevel"];
pub(super) const MAIN: &[&str] = &["show-ref", "--verify", "--end-of-options", "refs/heads/main"];
pub(super) const BASE: &[&str] = &["merge-base", "--end-of-options", B, A];
pub(super) const DIFF: &[&str] = &["diff-tree", "-r", "--no-renames", "--no-abbrev", "-z", A, B];

pub(super) fn files() -> ScriptedGitFiles {
    ScriptedGitFiles::new(vec![("w".into(), Folder(vec![])), ("file".into(), File(vec![]))], None)
}

pub(super) fn script(replies: Vec<GitReply>) -> ScriptedGitRun {
    ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect())
}

pub(super) fn ok(text: &str) -> GitReply {
    GitReply::Ok(text.as_bytes().to_vec())
}

pub(super) fn head(root: &str) -> GitReply {
    ok(&format!("worktree /main\0HEAD {A}\0branch refs/heads/main\0\0\
        worktree {root}\0HEAD {B}\0branch refs/heads/topic\0\0"))
}

pub(super) fn unborn(branch: &str) -> GitReply {
    ok(&format!("worktree w\0HEAD 0000000000000000000000000000000000000000\0branch refs/heads/{branch}\0\0"))
}

pub(super) fn detached() -> GitReply {
    ok(&format!("worktree w\0HEAD {A}\0detached\0\0"))
}

pub(super) fn exit(code: i32, text: &str) -> GitReply {
    GitReply::Exit { status: Some(code), stderr: text.into(), args: vec![], signal: None }
}

pub(super) fn reads(run: &ScriptedGitRun, expected: &[&[&str]]) {
    let calls = run.asked();
    assert_eq!(calls.len(), expected.len(), "{calls:?}");
    for (call, args) in calls.iter().zip(expected) {
        let GitAsked::Reply(req) = call else { panic!("{call:?}") };
        assert_eq!(req.args, [&["-c", "diff.autoRefreshIndex=false"][..], *args].concat());
        assert_eq!(req.cwd, Path::new("w"));
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
        assert!(req.control.is_none());
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}

#[test]
fn reads_inferred_layers() {
    let run = script(vec![ok("/linked\n"), head("/linked"), ok("ccvcslib.trunk\nmain\0"),
        ok(&format!("{A} refs/heads/main\n")), ok(A), ok("")]);
    assert_eq!(git_lineage(&run, &files(), Hook, Path::new("w")), Ok(Lineage::Layers(vec![
        Layer { branch: Some("main".into()), commit: Revision(A.into()), base: None, changes: vec![] },
        Layer { branch: Some("topic".into()), commit: Revision(B.into()), base: Some(Revision(A.into())), changes: vec![] },
    ])));
    reads(&run, &[TOPLEVEL, WORKTREES, CONFIG, MAIN, BASE, DIFF]);
    let run = script(vec![ok("w\n"), unborn("main")]);
    assert_eq!(git_lineage(&run, &files(), Hook, Path::new("w")), Err(VcsError::Failed("no commit".into())));
    reads(&run, &[TOPLEVEL, WORKTREES]);
    let run = script(vec![GitReply::NotAWorkingCopy]);
    assert_eq!(git_lineage(&run, &files(), Hook, Path::new("w")), Ok(Lineage::Flat));
    reads(&run, &[TOPLEVEL]);
    let run = script(vec![ok("w\n"), detached(), exit(1, "")]);
    let detached = git_lineage(&run, &files(), Hook, Path::new("w")).unwrap();
    assert_eq!(detached.depth(), 0);
    assert_eq!(detached, Lineage::Layers(vec![Layer {
        branch: None, commit: Revision(A.into()), base: None, changes: vec![],
    }]));
    reads(&run, &[TOPLEVEL, WORKTREES, CONFIG]);
}
