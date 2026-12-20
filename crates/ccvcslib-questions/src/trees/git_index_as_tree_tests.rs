// codechi:test zut
use crate::git_index_as_tree;
use ccvcslib_data::{GitEnvPolicy, IndexTreeOutcome::*, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitFilesAsked as Disk, GitLimit::{self, *}, GitReply, GitScripted};
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

type Call<'a> = (&'a str, Vec<&'a str>, &'a str, Option<&'a [u8]>, GitLimit);

pub(super) fn check_calls(run: &ScriptedGitRun, files: &ScriptedGitFiles, calls: &[Call<'_>], copy: bool) {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let folder = root.join("ccvcslib-run-0");
    let index = folder.join("index");
    let mut disk = vec![];
    if calls.iter().any(|call| call.2.starts_with("temp")) {
        disk.extend([Disk::TempDir, Disk::FreshName(root.into(), "ccvcslib-run".into()), Disk::CreateDir(folder.clone())]);
        if copy {
            disk.push(Disk::Copy("/store/index".into(), index.clone()));
        }
        disk.push(Disk::RemoveDirAll(folder));
    }
    assert_eq!(files.asked(), disk);
    assert_eq!(run.asked().len(), calls.len());
    for (ask, (cwd, args, kind, input, limit)) in run.asked().iter().zip(calls) {
        let GitAsked::Reply(req) = ask else { panic!("{ask:?}") };
        assert_eq!(req.cwd, Path::new(cwd));
        assert_eq!(req.policy, GitEnvPolicy::Hook);
        assert_eq!(&req.args, args);
        assert_eq!(req.stdin.as_deref(), *input);
        assert_eq!(req.limit, *limit);
        assert!(req.control.is_none());
        let mut env: Vec<(String, Option<String>)> = vec![
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ];
        if kind.starts_with("temp") {
            env.extend([
                ("GIT_INDEX_FILE".into(), Some(index.to_str().unwrap().into())),
                ("GIT_CONFIG_COUNT".into(), Some("1".into())),
                ("GIT_CONFIG_KEY_0".into(), Some("core.splitIndex".into())),
                ("GIT_CONFIG_VALUE_0".into(), Some("false".into())),
            ]);
        }
        if kind.ends_with("literal") {
            env.push(("GIT_LITERAL_PATHSPECS".into(), Some("1".into())));
        }
        assert_eq!(req.env, env);
    }
}

#[test]
fn git_index_as_tree_requests_and_answers() {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let ok = |s: &str| GitReply::Ok(s.as_bytes().to_vec());
    let exit = GitReply::Exit { status: Some(7), signal: None, args: vec![], stderr: "write failed\n".into() };
    let failed = Err(VcsError::Failed(VcsFailure::new("write failed", Some(7))));
    let signal = GitReply::Exit { status: None, signal: Some(9), args: vec!["write-tree".into()], stderr: "stop".into() };
    let mut stopped = VcsFailure::new("stop", None);
    stopped.signal = Some(9);
    stopped.args = vec!["write-tree".into()];
    let top = ok("/top\n");
    let id = "a".repeat(40);
    let empty = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let cfg = "diff.autoRefreshIndex=false";
    let calls = [
        ("sub", vec!["-c", cfg, "rev-parse", "--path-format=absolute", "--git-path", "index"], "stored", None, Bounded),
        ("sub", vec!["write-tree"], "temp", None, BoundedWrite),
        ("sub", vec!["-c", cfg, "rev-parse", "--show-toplevel"], "stored", None, Bounded),
        ("/top", vec!["-c", cfg, "ls-files", "--unmerged", "-z"], "temp", None, Bounded),
    ];
    for (present, replies, answer) in [
        (true, vec![ok(&format!("{id}\n"))], Ok(Tree(Revision(id)))),
        (false, vec![ok(empty)], Ok(Tree(Revision(empty.into())))),
        (true, vec![ok("bad")], Err(VcsError::Failed("write-tree answered no tree id: \"bad\"".into()))),
        (true, vec![signal], Err(VcsError::Failed(stopped))),
        (true, vec![GitReply::Unavailable], Err(VcsError::Unavailable)),
        (true, vec![GitReply::Failed("wait".into())], Err(VcsError::Failed("wait".into()))),
        (true, vec![exit.clone(), GitReply::Unavailable], failed.clone()),
        (true, vec![exit.clone(), top.clone(), GitReply::Unavailable], failed.clone()),
        (true, vec![exit.clone(), top.clone(), ok("")], failed),
        (true, vec![exit.clone(), top.clone(), ok("bad\0")], Err(VcsError::Failed("unmerged record without a tab: \"bad\"".into()))),
        (true, vec![exit, top, ok("100644 ab 1\tz\x00100644 cd 2\tz\x00100644 ef 2\ta/b\0")],
            Ok(Unmerged(vec!["z".into(), "a/b".into()]))),
    ] {
        let mut paths = vec![(root.into(), ScriptedPath::Folder(vec![]))];
        if present { paths.push(("/store/index".into(), ScriptedPath::File(vec![1]))); }
        let files = ScriptedGitFiles::new(paths, None).with_temp_dir(root.into());
        let count = replies.len() + 1;
        let script = [ok("/store/index\n")].into_iter().chain(replies).map(|r| GitScripted::Reply(Ok(r))).collect();
        let run = ScriptedGitRun::new(script);
        assert_eq!(git_index_as_tree(&run, &files, GitEnvPolicy::Hook, Path::new("sub")), answer);
        check_calls(&run, &files, &calls[..count], true);
    }
}
