// codechi:test zut
use crate::{scripted_output, GitAsked, GitLimit, GitLockPathsRequest, GitReply, GitRequest, GitRun, GitScripted, ScriptedGitRun};
use ccvcslib_data::GitEnvPolicy;
use std::path::Path;

fn request(arg: &str) -> GitRequest {
    GitRequest {
        cwd: "work".into(),
        args: vec![arg.into()],
        policy: GitEnvPolicy::Lifecycle,
        env: Vec::new(),
        stdin: None,
        limit: GitLimit::Bounded,
        control: None,
    }
}

#[test]
fn asked_records_each_method_and_request_in_answer_order() {
    let run = ScriptedGitRun::new(vec![
        GitScripted::Reply(Ok(GitReply::Ok(vec![1]))),
        GitScripted::Output(Ok(scripted_output(2, &[], &[]))),
        GitScripted::Counted(Ok((scripted_output(0, &[], &[]).status, 3, vec![]))),
        GitScripted::Reply(Ok(GitReply::Ok(vec![4]))),
        GitScripted::Output(Ok(scripted_output(5, &[], &[]))),
        GitScripted::Reply(Ok(GitReply::Ok(vec![6]))),
        GitScripted::LockPaths(Ok(vec!["index.lock".into()])),
        GitScripted::Armed(true),
        GitScripted::LocksLeft(vec!["index.lock".into()]),
        GitScripted::Reply(Ok(GitReply::Ok(vec![8]))),
        GitScripted::Program(Ok(Path::new("git").to_path_buf())),
    ]);
    assert_eq!(run.reply(&request("status")).unwrap(), GitReply::Ok(vec![1]));
    assert_eq!(run.output(&request("diff")).unwrap().status.code(), Some(2));
    assert_eq!(run.counted(&request("ls-files")).unwrap().1, 3);
    assert_eq!(run.signing(&request("commit-tree")).unwrap(), GitReply::Ok(vec![4]));
    assert_eq!(run.hook(&request("hook")).unwrap().status.code(), Some(5));
    assert_eq!(run.no_config(&request("config")).unwrap(), GitReply::Ok(vec![6]));
    let locks = GitLockPathsRequest {
        policy: GitEnvPolicy::Lifecycle,
        dir: "repo".into(),
        index: true,
        refs: vec![],
        shallow: false,
        config: false,
        config_worktree: false,
        control: None,
    };
    assert_eq!(run.lock_paths(&locks).unwrap(), [Path::new("index.lock")]);
    assert!(run.armed());
    let watched = vec![Path::new("index.lock").to_path_buf()];
    let result = run.locks_left_after(&watched, || run.reply(&request("nested")));
    assert_eq!(result, (Ok(GitReply::Ok(vec![8])), watched.clone()));
    assert_eq!(run.program().unwrap(), Path::new("git"));
    use GitAsked::*;
    let calls = run.asked();
    let [Reply(a), Output(b), Counted(c), Signing(d), Hook(e), NoConfig(f), LockPaths(g), Armed, LocksLeftAfter(h), Reply(i), Program] = calls.as_slice() else {
        panic!("unexpected calls: {calls:?}");
    };
    for (call, arg) in [(a, "status"), (b, "diff"), (c, "ls-files"), (d, "commit-tree"), (e, "hook"), (f, "config")] {
        assert_eq!(call.args, [arg]);
    }
    assert_eq!(g.dir, Path::new("repo"));
    assert_eq!(*h, watched);
    assert_eq!(i.args, ["nested"]);
}

#[test]
fn batch_error_consumes_one_answer_and_records_the_call() {
    use ccvcslib_data::VcsError;
    let run = ScriptedGitRun::new(vec![
        GitScripted::Batch(Err(VcsError::Unavailable)),
        GitScripted::Batch(Ok(b"a blob 3\nabc\n".to_vec())),
    ]);
    assert_eq!(run.object_heads(&request("cat-file"), 0), Err(VcsError::Unavailable));
    assert_eq!(run.object_heads(&request("cat-file"), 1), Ok(vec![b"a".to_vec()]));
    assert!(matches!(run.asked().as_slice(), [GitAsked::ObjectHeads(_, 0), GitAsked::ObjectHeads(_, 1)]));
}

#[test]
#[should_panic(expected = "object_heads")]
fn object_heads_requires_batch() {
    let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(GitReply::Ok(vec![])))]);
    let _ = run.object_heads(&request("cat-file"), 1);
}

#[test]
#[should_panic(expected = "signing")]
fn wrong_answer_kind_names_the_method() {
    let run = ScriptedGitRun::new(vec![GitScripted::LockPaths(Ok(vec![]))]);
    let _ = run.signing(&request("commit-tree"));
}

#[test]
#[should_panic(expected = "hook")]
fn missing_answer_names_the_method() {
    let _ = ScriptedGitRun::new(vec![]).hook(&request("hook"));
}
