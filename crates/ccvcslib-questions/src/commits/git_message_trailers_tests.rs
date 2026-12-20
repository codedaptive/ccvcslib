// codechi:test zut
use crate::git_message_trailers;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};

#[test]
fn git_message_trailers_requests_and_answers() {
    for (reply, expected) in [
        (Ok(GitReply::Ok(b"Key: one\nKey: two\n".to_vec())), Ok(vec![("Key".into(), "one".into()), ("Key".into(), "two".into())])),
        (Ok(GitReply::Exit { status: Some(2), args: vec![], stderr: "bad".into(), signal: None }), Err(Some(2))),
        (Err(VcsError::Failed("folder".into())), Err(None)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        let result = git_message_trailers(&run, Lifecycle, "m\n---\n\nKey: one\nKey: two");
        assert_eq!(result.map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::NoConfig(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args, ["interpret-trailers", "--parse", "--no-divider"]);
        assert_eq!(req.stdin, Some(b"m\n---\n\nKey: one\nKey: two".to_vec()));
        assert_eq!(req.env, [("GIT_NO_LAZY_FETCH".into(), Some("1".into()))]);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert!(req.cwd.as_os_str().is_empty());
    }
}
