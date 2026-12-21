// codechi:test zut
use crate::git_put_on_branch;
use ccvcslib_data::{GitEnvPolicy, OperationLabel, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_put_on_branch_refuses_before_any_run() {
    let dir = Path::new("repo");
    let bad_label = OperationLabel { name: "GIT_DIR".into(), value: "/tmp".into() };
    for (branch, label, message) in [
        ("refs/heads/main", Some(&bad_label), "label not allowed"),
        ("main", Some(&bad_label), "label not allowed"),
        ("main", None, "not a full ref name"),
        ("refs/a\0", None, r#"ref name holds a NUL or line break: "refs/a\0""#),
        ("refs/a\n", None, r#"ref name holds a NUL or line break: "refs/a\n""#),
        ("refs/a\r", None, r#"ref name holds a NUL or line break: "refs/a\r""#),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(
            git_put_on_branch(&run, GitEnvPolicy::Lifecycle, dir, branch, label),
            Err(VcsError::Failed(message.into())),
            "{branch:?}"
        );
        assert!(run.asked().is_empty());
    }
}

#[test]
fn git_put_on_branch_requests_and_answers() {
    let dir = Path::new("repo");
    let branch = "refs/heads/main";
    let policy = GitEnvPolicy::Lifecycle;
    let label = OperationLabel { name: "ACTION".into(), value: "attach".into() };
    let found = GitReply::Ok(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa refs/heads/main\n".to_vec());
    let exit = |why: &str| GitReply::Exit { status: Some(128), stderr: why.into(), args: vec![], signal: None };
    for (lookup, write, expected) in [
        (exit("fatal: 'refs/heads/main' - not a valid ref\n"), None, Err(VcsError::Failed("no such ref: refs/heads/main".into()))),
        (found.clone(), Some(GitReply::Ok(vec![])), Ok(())),
        (found, Some(exit("locked\n")), Err(VcsError::Failed(ccvcslib_data::VcsFailure::new("locked", Some(128))))),
    ] {
        let mut script = vec![GitScripted::Reply(Ok(lookup))];
        let present = write.is_some();
        if let Some(reply) = write {
            script.extend([
                GitScripted::LockPaths(Ok(vec!["HEAD.lock".into()])),
                GitScripted::LocksLeft(vec![]),
                GitScripted::Reply(Ok(reply)),
            ]);
        }
        let run = ScriptedGitRun::new(script);
        assert_eq!(git_put_on_branch(&run, policy, dir, branch, Some(&label)), expected);
        let asked = run.asked();
        let [GitAsked::Reply(read), rest @ ..] = &asked[..] else { panic!("{asked:?}") };
        assert_eq!(read.args, ["-c", "diff.autoRefreshIndex=false", "show-ref", "--verify", "--end-of-options", branch]);
        assert_eq!(read.limit, GitLimit::Bounded);
        assert_eq!(read.cwd, dir);
        assert_eq!(read.policy, policy);
        assert!(read.stdin.is_none() && read.control.is_none());
        let mut env = vec![
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ];
        assert_eq!(read.env, env);
        if !present {
            assert!(rest.is_empty());
            continue;
        }
        let [GitAsked::LockPaths(paths), GitAsked::LocksLeftAfter(locks), GitAsked::Reply(req)] = rest
        else { panic!("{asked:?}") };
        assert_eq!(paths.dir, dir);
        assert_eq!(paths.policy, policy);
        assert_eq!(paths.refs, ["HEAD"]);
        assert!(!paths.index && !paths.shallow && !paths.config && !paths.config_worktree);
        assert!(paths.control.is_none() && req.control.is_none() && req.stdin.is_none());
        assert_eq!(locks, &[Path::new("HEAD.lock")]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, policy);
        assert_eq!(req.args, ["symbolic-ref", "--end-of-options", "HEAD", branch]);
        assert_eq!(req.limit, GitLimit::Unlimited);
        env.push(("ACTION".into(), Some("attach".into())));
        assert_eq!(req.env, env);
    }
}
