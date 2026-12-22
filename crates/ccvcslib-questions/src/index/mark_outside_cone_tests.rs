// codechi:test zut
use crate::mark_outside_cone;
use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit::*, GitReply, GitScripted};
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedGitRun, ScriptedPath::*};
use std::path::Path;

#[test]
fn mark_outside_cone_selects_only_outside_entries() {
    let top = Path::new("repo");
    let root = if cfg!(windows) { "C:/tmp" } else { "/tmp" };
    let entries = b"in\0file\0link\0dir\0missing\0plain/blocked\0";
    let all = b"file\0link\0dir\0missing\0plain/blocked\0";
    let denied = if cfg!(windows) { r"cannot read repo\blocked: permission denied" } else {
        "cannot read repo/blocked: permission denied"
    };
    for (absent, limit, entries, inside, marked, write, paths, expected) in [
        (false, Bounded, &entries[..], &b"in\0"[..], &all[..], BoundedWrite, vec![], Ok(all.to_vec())),
        (true, Unlimited, entries, b"in\0", b"missing\0plain/blocked\0", Unlimited,
            vec!["file", "link", "dir", "missing", "plain/blocked"], Ok(b"missing\0plain/blocked\0".to_vec())),
        (false, Bounded, entries, entries, b"", BoundedWrite, vec![], Ok(vec![])),
        (true, Bounded, b"missing\0blocked\0", b"", b"", BoundedWrite, vec!["missing", "blocked"],
            Err(ccvcslib_data::VcsError::Failed(denied.into()))),
    ] {
        let files = ScriptedGitFiles::new(vec![
            (top.join("file"), File(vec![])), (top.join("link"), Link("absent".into())),
            (top.join("dir"), Folder(vec![])),
            (top.join("plain"), File(vec![])),
            (top.join("blocked"), Unreachable(std::io::ErrorKind::PermissionDenied)),
        ], None).with_temp_dir(root.into());
        let ok = |out: &[u8]| GitScripted::Reply(Ok(GitReply::Ok(out.to_vec())));
        let mut script = vec![ok(entries), ok(inside)];
        let mut calls = vec![
            (vec!["ls-files", "-z"], None, limit),
            (vec!["sparse-checkout", "check-rules", "-z"], Some(entries), limit),
        ];
        if !marked.is_empty() {
            script.push(ok(b""));
            calls.push((vec!["update-index", "-z", "--skip-worktree", "--stdin"], Some(marked), write));
        }
        let run = ScriptedGitRun::new(script);
        let env = [("GIT_INDEX_FILE", Some("idx"))];
        let answer = mark_outside_cone(&run, &files, GitEnvPolicy::Hook, top, &env, &["-c", "a.b=c"], limit, absent);
        assert_eq!(answer, expected, "{entries:?}");
        assert_eq!(files.asked(), paths.iter().map(|p| GitFilesAsked::Kind(top.join(p), false)).collect::<Vec<_>>());
        assert_eq!(run.asked().len(), calls.len());
        for (ask, (args, input, bound)) in run.asked().iter().zip(calls) {
            let GitAsked::Reply(req) = ask else { panic!() };
            assert_eq!(req.args, [["-c", "a.b=c", "-c", "diff.autoRefreshIndex=false"].as_slice(), &args].concat());
            assert_eq!(req.cwd, top);
            assert_eq!(req.policy, GitEnvPolicy::Hook);
            assert_eq!(req.env, [("GIT_INDEX_FILE".into(), Some("idx".into()))]);
            assert_eq!(req.stdin.as_deref(), input);
            assert_eq!(req.limit, bound);
            assert!(req.control.is_none());
        }
    }
}
