// codechi:test zut
use super::git_commit_tree_tests::check_commit;
use crate::git_commit_with_hooks;
use ccvcslib_data::{CommitHook, GitEnvPolicy::{Hook, Lifecycle}, HookedCommit, Person, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked as Asked, GitLimit, GitReply, GitScripted, scripted_output};
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn git_commit_with_hooks_refuses_before_any_run() {
    let id = Revision("1111111111111111111111111111111111111111".into());
    let short = Revision("abc".into());
    let bad = Person { name: "a<b".into(), email: "e@x".into(), date: "1 +0000".into() };
    for (case, tree, parents, message, author, committer, error) in [
        ("tree", &short, vec![], "m", None, None, "not a revision id"),
        ("parent", &id, vec![short.clone()], "m", None, None, "not a revision id"),
        ("message", &id, vec![], "m\0", None, None, "message contains NUL"),
        ("author", &id, vec![], "m", Some(&bad), None, "GIT_AUTHOR_NAME holds a character git cannot record: \"a<b\""),
        ("committer", &id, vec![], "m", None, Some(&bad), "GIT_COMMITTER_NAME holds a character git cannot record: \"a<b\""),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        let files = ScriptedGitFiles::new(vec![], None);
        let answer = git_commit_with_hooks(
            &run, &files, Lifecycle, Path::new("repo"), tree, &parents, message, author, committer,
        );
        assert_eq!(answer, Err(VcsError::Failed(error.into())), "{case}");
        assert!(run.asked().is_empty() && files.asked().is_empty(), "{case}");
    }
}

#[test]
fn git_commit_with_hooks_outcomes() {
    for (exit, expected) in [
        (0, HookedCommit::Committed { commit: Revision("d".repeat(40)), message: " m\nnext".into() }),
        (17, HookedCommit::Refused { hook: CommitHook::PreCommit, exit: 17, output: "out\nerr\n".into() }),
    ] {
        check_hooks(None, exit, None, |run, files, tree, parents, author| {
            assert_eq!(git_commit_with_hooks(run, files, Hook, Path::new("repo"), tree, parents,
                " m\nnext", Some(author), None), Ok(expected));
        });
    }
}

pub(super) fn check_hooks(
    config: Option<bool>, exit: i32, signing: Option<GitReply>,
    check: impl FnOnce(&ScriptedGitRun, &ScriptedGitFiles, &Revision, &[Revision], &Person),
) {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let index = root.join("ccvcslib-run-0");
    let folder = root.join("ccvcslib-run-1");
    let path = folder.join("message");
    let files = ScriptedGitFiles::new(vec![(root.into(), ScriptedPath::Folder(vec![]))], None)
        .with_temp_dir(root.into());
    let reply = |bytes: &[u8]| GitScripted::Reply(Ok(GitReply::Ok(bytes.to_vec())));
    let mut script = vec![];
    if let Some(sign) = config {
        script.push(reply(if sign { b"true\0" } else { b"false\0" }));
    }
    script.extend([
        reply(b"true\n"), reply(b"tree\n"), reply(b""),
        GitScripted::Output(Ok(scripted_output(exit, b"out\n", b"err\n"))),
    ]);
    let mut calls = vec![Asked::TempDir, Asked::FreshName(root.into(), "ccvcslib-run".into()),
        Asked::CreateDir(index.clone())];
    if exit == 0 {
        script.extend([GitScripted::Output(Ok(scripted_output(0, b"", b""))), reply(&[b'a'; 40]), reply(&[b'd'; 40])]);
        calls.extend([Asked::TempDir, Asked::FreshName(root.into(), "ccvcslib-run".into()),
            Asked::CreateDir(folder.clone()), Asked::Write(path.clone(), b" m\nnext".to_vec()),
            Asked::ReadBytes(path.clone()), Asked::RemoveDirAll(folder)]);
    }
    if let Some(result) = signing {
        script.push(GitScripted::Reply(Ok(result)));
    }
    calls.push(Asked::RemoveDirAll(index.clone()));
    let run = ScriptedGitRun::new(script);
    let author = Person { name: "Alice".into(), email: "a@example.org".into(), date: "1234567890 +0100".into() };
    check(&run, &files, &Revision("1".repeat(40)), &[Revision("b".repeat(40)), Revision("c".repeat(40))], &author);
    assert_eq!(files.asked(), calls);
    check_requests(&run.asked(), config, exit, &index, &path);
}

fn check_requests(asked: &[GitAsked], config: Option<bool>, exit: i32, index: &Path, path: &Path) {
    let mut requests = asked.iter();
    if config.is_some() {
        let Some(GitAsked::Reply(read)) = requests.next() else { panic!("{asked:?}") };
        assert_eq!(read.args, ["-c", "diff.autoRefreshIndex=false", "config", "-z", "--type=bool", "--get", "commit.gpgsign"]);
        assert_eq!(read.limit, GitLimit::Bounded);
    }
    let [GitAsked::Reply(bare), GitAsked::Reply(kind), GitAsked::Reply(seed), GitAsked::Hook(pre), rest @ ..]
        = requests.as_slice() else { panic!("{asked:?}") };
    let hooks = if cfg!(windows) { "core.hooksPath=NUL" } else { "core.hooksPath=/dev/null" };
    assert_eq!(bare.args, ["rev-parse", "--is-bare-repository"]);
    assert_eq!(kind.args, ["-c", "diff.autoRefreshIndex=false", "cat-file", "-t", "--end-of-options", &"1".repeat(40)]);
    assert_eq!(seed.args, ["-c", hooks, "read-tree", "--end-of-options", &"1".repeat(40)]);
    assert_eq!(pre.args, ["hook", "run", "--ignore-missing", "pre-commit"]);
    assert_eq!(pre.env[0], ("GIT_INDEX_FILE".into(), Some(index.join("index").to_str().unwrap().into())));
    if exit != 0 {
        assert!(rest.is_empty());
        return;
    }
    let [GitAsked::Hook(msg), GitAsked::Reply(write), GitAsked::Reply(commit), tail @ ..] = rest
    else { panic!("{asked:?}") };
    assert_eq!(msg.args, ["hook", "run", "--ignore-missing", "commit-msg", "--", path.to_str().unwrap()]);
    assert_eq!(msg.env, pre.env);
    assert_eq!(write.args, ["-c", hooks, "write-tree"]);
    assert_eq!(seed.env[3..], pre.env);
    assert_eq!(write.env, seed.env);
    check_commit(commit, "--no-gpg-sign", GitLimit::Bounded);
    if config == Some(true) {
        let [GitAsked::Signing(sign)] = tail else { panic!("{asked:?}") };
        check_commit(sign, "-S", GitLimit::BoundedWrite);
    } else {
        assert!(tail.is_empty());
    }
}
