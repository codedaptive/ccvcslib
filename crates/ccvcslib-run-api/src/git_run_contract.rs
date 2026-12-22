use crate::{scripted_output, GitAsked, GitLimit, GitReply, GitRequest, GitRun, GitRunFixture, GitScripted};
use ccvcslib_data::{CallControl, CancelHandle, GitEnvPolicy, Stop, VcsError, VcsFailure};
use std::time::Duration;

pub fn git_run_contract(fixture: &impl GitRunFixture) {
    let request = |args: &[&str]| GitRequest {
        cwd: fixture.cwd().to_owned(),
        args: args.iter().map(Into::into).collect(),
        policy: GitEnvPolicy::Hook,
        env: vec![("LC_ALL".into(), Some("C".into()))],
        stdin: None,
        limit: GitLimit::Bounded,
        control: None,
    };
    let mut set = request(&["config", "--get", "ccvcslib.contract"]);
    set.env.extend([
        ("GIT_CONFIG_COUNT".into(), Some("1".into())),
        ("GIT_CONFIG_KEY_0".into(), Some("ccvcslib.contract".into())),
        ("GIT_CONFIG_VALUE_0".into(), Some("from request".into())),
    ]);
    let mut removed = set.clone();
    removed.env.push(("GIT_CONFIG_COUNT".into(), None));
    let rows = [
        (
            "stdin and stdout bytes",
            GitRequest {
                stdin: Some(b"a\0\xff\n".to_vec()),
                ..request(&["-c", "alias.echo-input=!cat", "echo-input"])
            },
            scripted_output(0, b"a\0\xff\n", b""),
        ),
        (
            "fatal exit and stderr bytes",
            request(&["rev-parse", "--verify"]),
            scripted_output(128, b"", b"fatal: Needed a single revision\n"),
        ),
        ("environment set", set, scripted_output(0, b"from request\n", b"")),
        ("environment removed", removed, scripted_output(1, b"", b"")),
    ];
    let runner = fixture.runner(rows.iter().map(|(_, _, out)| GitScripted::Output(Ok(out.clone()))).collect());
    for (index, (name, req, expected)) in rows.into_iter().enumerate() {
        assert_eq!(runner.output(&req), Ok(expected), "{name}");
        check_record(fixture.asked(&runner), index + 1, GitAsked::Output(req), name);
    }

    let cancel = CancelHandle::new();
    cancel.cancel();
    let stops = [
        ("deadline", CallControl::default().deadline(Duration::ZERO), Stop::DeadlinePassed),
        ("cancel", CallControl::default().cancel(&cancel), Stop::Cancelled),
    ];
    for (name, control, stop) in stops {
        let expected = Err(VcsError::Stopped { stop, locks_left: vec![] });
        let runner = fixture.runner(vec![GitScripted::Reply(expected.clone())]);
        let req = GitRequest { control: Some(control), ..request(&["version"]) };
        assert_eq!(runner.reply(&req), expected, "{name}");
        check_record(fixture.asked(&runner), 1, GitAsked::Reply(req), name);
    }
    fixture.short_bounds(|| {
        let runner = fixture.runner(vec![GitScripted::Reply(Ok(GitReply::Unavailable))]);
        let stall = request(&["-c", "alias.stall=!sleep 30", "stall"]);
        assert_eq!(runner.reply(&stall), Ok(GitReply::Unavailable), "stall limit");
        check_record(fixture.asked(&runner), 1, GitAsked::Reply(stall), "stall limit");
    });

    let oversized = "x".repeat(4 * 1024 * 1024);
    let mut failure: VcsFailure = "git could not be started: argument list too long".into();
    failure.args = vec![oversized.clone()];
    #[cfg(unix)]
    { failure.os_error = Some(7); }
    let runner = fixture.runner(vec![GitScripted::Output(Err(VcsError::Failed(failure)))]);
    let req = request(&[&oversized]);
    let Err(VcsError::Failed(error)) = runner.output(&req) else {
        panic!("start failure: expected Failed");
    };
    check_record(fixture.asked(&runner), 1, GitAsked::Output(req), "start failure");
    assert!(error.message.starts_with("git could not be started: "), "start failure: message");
    assert_eq!((error.exit_status, error.signal), (None, None), "start failure: no exit");
    assert!(error.args == [oversized], "start failure: arguments");
    #[cfg(unix)]
    assert_eq!(error.os_error, Some(7), "start failure: E2BIG");

    crate::git_run_scope_rows::git_run_scope_rows(fixture);
    crate::git_run_object_heads_rows::git_run_object_heads_rows(fixture);
}

fn check_record(asked: Option<Vec<GitAsked>>, count: usize, sent: GitAsked, name: &str) {
    let Some(asked) = asked else { return };
    assert_eq!(asked.len(), count, "{name}: request count");
    let (actual, expected) = match (asked.last(), sent) {
        (Some(GitAsked::Output(actual)), GitAsked::Output(expected))
        | (Some(GitAsked::Reply(actual)), GitAsked::Reply(expected)) => (actual, expected),
        _ => panic!("{name}: wrong method recorded"),
    };
    assert_eq!(actual.cwd, expected.cwd, "{name}: cwd");
    assert_eq!(actual.policy, expected.policy, "{name}: policy");
    assert!(actual.args == expected.args, "{name}: arguments");
    assert_eq!(actual.stdin, expected.stdin, "{name}: stdin");
    assert_eq!(actual.env, expected.env, "{name}: environment");
    assert_eq!(actual.limit, expected.limit, "{name}: limit");
    assert_eq!(actual.control.is_some(), expected.control.is_some(), "{name}: control");
}
