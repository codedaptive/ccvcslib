// codechi:test zut
use super::check_request;
use crate::git_push_refs;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, OperationLabel, PushCheck, PushOutcome::*, PushRefusal::*, PushReport, RefPush, Revision, VcsError};
use ccvcslib_run_api::{scripted_output, GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_push_refs_contract() {
    let dir = Path::new("repo");
    let id = Revision("1111111111111111111111111111111111111111".into());
    let create = RefPush { local: Some(id.clone()), remote_ref: "refs/heads/a".into(), check: PushCheck::MustNotExist };
    let ff = RefPush { local: Some(id.clone()), remote_ref: "refs/heads/b".into(), check: PushCheck::FastForwardOnly };
    let delete = RefPush { local: None, remote_ref: "refs/heads/c".into(), check: PushCheck::At(id) };
    let bad = OperationLabel { name: "PATH".into(), value: "bad".into() };
    let refused = |msg: &str| Err(VcsError::Failed(msg.into()));
    let remote_error = || refused("not a usable remote name");
    for (case, remote, pushes, label, answer) in [
        ("empty", "-x", vec![], Some(&bad), Ok(PushReport { outcomes: vec![], remote_messages: vec![] })),
        ("label", "origin", vec![create.clone()], Some(&bad), refused("label not allowed")),
        ("dash", "-x", vec![create.clone()], None, remote_error()),
        ("nul", "x\0", vec![create.clone()], None, remote_error()),
        ("blank", "", vec![create.clone()], None, remote_error()),
        ("refspec", "origin", vec![RefPush { remote_ref: "refs/*".into(), ..create.clone() }], None,
            refused("ref name not usable in a refspec: refs/*")),
        ("duplicate", "origin", vec![create.clone(), create.clone()], None, refused("ref given twice: refs/heads/a")),
        ("delete ff", "origin", vec![RefPush { local: None, ..ff.clone() }], None, refused("a delete needs At: refs/heads/b")),
        ("delete new", "origin", vec![RefPush { local: None, ..create.clone() }], None, refused("a delete needs At: refs/heads/a")),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(git_push_refs(&run, Lifecycle, dir, remote, &pushes, label, false), answer, "{case}");
        assert!(run.asked().is_empty(), "{case}");
    }
    let label = OperationLabel { name: "OP".into(), value: "publish".into() };
    let pushes = [create, ff, delete];
    for (case, atomic, code, stdout, stderr, outcomes, messages) in [
        ("success", false, 0, "-\t:refs/heads/c\tdeleted\n*\tx:refs/heads/a\tnew\n \tx:refs/heads/b\tff\n",
            "remote: accepted\n", vec![Pushed, Pushed, Pushed], vec!["accepted".into()]),
        ("refused", false, 1, "!\tx:refs/heads/b\t(non-fast-forward)\n!\tx:refs/heads/a\t(hook declined)\n!\t:refs/heads/c\t(stale info)\n",
            "remote: https://u:p@h/r  \x1b[K\rremote:\nerror: git\nremote:   end  ",
            vec![Refused(HookDeclined), Refused(NotFastForward), Refused(Stale)],
            vec!["https://***@h/r".into(), "".into(), "  end".into()]),
        ("atomic", true, 1, "!\t:refs/heads/c\t(atomic push failed)\n=\tx:refs/heads/b\t[up to date]\n!\tx:refs/heads/a\t(stale info)\n",
            "remote: stale\n", vec![Refused(Stale), UpToDate, Refused(Other("atomic push failed".into()))], vec!["stale".into()]),
        ("local", false, 1, "", "hook refused", vec![], vec![]),
        ("unsupported", true, 128, "", "unsupported atomic", vec![], vec![]),
    ] {
        let armed = matches!(case, "success" | "atomic");
        let mut script = vec![GitScripted::Armed(armed)];
        if armed {
            script.push(GitScripted::Reply(Ok(GitReply::Ok(b"remote.origin.fetch\n+refs/heads/*:refs/remotes/o/*\0".to_vec()))));
            script.push(GitScripted::LockPaths(Ok(vec!["tracking.lock".into()])));
        }
        script.push(GitScripted::LocksLeft(vec![]));
        script.push(GitScripted::Output(Ok(scripted_output(code, stdout.as_bytes(), stderr.as_bytes()))));
        let run = ScriptedGitRun::new(script);
        let remote = if case == "local" { "/bare" } else { "origin" };
        let result = git_push_refs(&run, Lifecycle, dir, remote, &pushes, Some(&label), atomic);
        if outcomes.is_empty() {
            let Err(VcsError::Failed(err)) = result else { panic!("{case}") };
            assert_eq!((err.exit_status, err.message.as_str()), (Some(code), stderr), "{case}");
        } else {
            assert_eq!(result, Ok(PushReport { outcomes, remote_messages: messages }), "{case}");
        }
        let asked = run.asked();
        let [GitAsked::Armed, setup @ .., GitAsked::LocksLeftAfter(locks), GitAsked::Output(req)] = &asked[..]
            else { panic!("{case}") };
        let mut args = vec!["push", "--porcelain", "--no-follow-tags", "--recurse-submodules=no", "--no-signed"];
        if atomic {
            args.push("--atomic");
        }
        if armed {
            let [GitAsked::Reply(config), GitAsked::LockPaths(paths)] = setup else { panic!("{case}") };
            check_request(case, config, &["config", "-z", "--get-regexp", r"^remote\..*\.(url|fetch)$"], GitLimit::Bounded, None);
            assert_eq!(paths.refs, ["refs/remotes/o/a", "refs/remotes/o/b", "refs/remotes/o/c"], "{case}");
            assert_eq!((paths.dir.as_path(), paths.policy), (dir, Lifecycle), "{case}");
            assert!(!paths.index && !paths.shallow && !paths.config && !paths.config_worktree && paths.control.is_none(), "{case}");
            assert_eq!(locks, &[Path::new("tracking.lock")], "{case}");
        } else {
            assert!(setup.is_empty() && locks.is_empty(), "{case}");
        }
        args.extend(["--force-with-lease=refs/heads/a:", "--force-with-lease=refs/heads/c:1111111111111111111111111111111111111111",
            "--end-of-options", remote, "1111111111111111111111111111111111111111:refs/heads/a",
            "1111111111111111111111111111111111111111:refs/heads/b", ":refs/heads/c"]);
        check_request(case, req, &args, GitLimit::Unlimited, Some(("OP", "publish")));
    }
}
