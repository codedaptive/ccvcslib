// codechi:test zut

use ccvcslib_run_api::{ScriptedGitRun, GitAsked, GitScripted, GitReply, GitLimit};
use crate::git_message_with_trailers;
use ccvcslib_data::{GitEnvPolicy, VcsError};

#[test]
fn git_message_with_trailers_refuses_before_any_run() {
    for (message, key, value) in [
        ("m\0", "Key", "value"),
        ("m", "", "value"),
        ("m", "-Key", "value"),
        ("m", "Ke:y", "value"),
        ("m", "Ke=y", "value"),
        ("m", "Ke\ny", "value"),
        ("m", "Ke\ry", "value"),
        ("m", "Ke\0y", "value"),
        ("m", "Key", "val\nue"),
        ("m", "Key", "val\rue"),
        ("m", "Key", "val\0ue"),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        let answer = git_message_with_trailers(&run, GitEnvPolicy::Lifecycle, message, &[(key.into(), value.into())]);
        assert!(run.asked().is_empty());
        let Err(VcsError::Failed(failure)) = &answer else { panic!("{message:?} {key:?} {value:?}: {answer:?}") };
        assert_eq!(failure.exit_status, None, "{message:?} {key:?} {value:?}");
    }
}

#[test]
fn git_message_with_trailers_requests_and_answers() {
    let trailers = vec![("A".into(), "one".into()), ("B".into(), "two".into())];
    for (pairs, reply, expected) in [
        (vec![], Ok(GitReply::Ok(b"m\n".to_vec())), Ok("m\n".into())),
        (trailers, Ok(GitReply::Ok(b"m\n\nA: one\nB: two\n".to_vec())), Ok("m\n\nA: one\nB: two\n".into())),
        (vec![], Ok(GitReply::Exit { status: Some(2), args: vec![], stderr: "bad".into(), signal: None }), Err(Some(2))),
        (vec![], Err(VcsError::Failed("folder".into())), Err(None)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        let result = git_message_with_trailers(&run, GitEnvPolicy::Lifecycle, "m", &pairs);
        assert_eq!(result.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::NoConfig(req)] = &run.asked()[..] else { panic!() };
        let mut args = vec!["interpret-trailers", "--no-divider"];
        if !pairs.is_empty() {
            args.extend(["--trailer=A=one", "--trailer=B=two"]);
        }
        assert_eq!(req.args, args);
        assert!(req.env.is_empty());
        assert!(req.cwd.as_os_str().is_empty());
        assert_eq!(req.stdin, Some(b"m".to_vec()));
        assert_eq!(req.limit, GitLimit::Bounded);
    }
}
