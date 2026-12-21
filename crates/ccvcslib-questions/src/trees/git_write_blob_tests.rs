// codechi:test zut
use crate::git_write_blob;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn write_blob_requests_and_answers() {
    let dir = Path::new("repo");
    let bytes = b"a\0\r\nb".as_slice();
    let id = "a".repeat(40);
    let exit = GitReply::Exit { status: Some(7), stderr: "denied\n".into(), args: vec![], signal: None };
    for (input, reply, expected) in [
        (bytes, GitReply::Ok(format!("{id}\n").into_bytes()), Ok(Revision(id))),
        (&[], GitReply::Ok(vec![b'b'; 64]), Ok(Revision("b".repeat(64)))),
        (bytes, GitReply::Ok(b"bad".to_vec()), Err(VcsError::Failed("hash-object answered no blob id: \"bad\"".into()))),
        (bytes, GitReply::Ok(vec![]), Err(VcsError::Failed("empty answer".into()))),
        (bytes, exit, Err(VcsError::Failed(VcsFailure::new("denied", Some(7))))),
        (bytes, GitReply::Unavailable, Err(VcsError::Unavailable)),
        (bytes, GitReply::Failed("start".into()), Err(VcsError::Failed("start".into()))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_write_blob(&run, GitEnvPolicy::Hook, dir, input), expected, "{input:?}");
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("expected one blob write") };
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, GitEnvPolicy::Hook);
        assert_eq!(req.args, ["hash-object", "-w", "--no-filters", "--stdin"]);
        assert_eq!(req.stdin.as_deref(), Some(input));
        assert_eq!(req.limit, GitLimit::Bounded);
        assert!(req.control.is_none());
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ]);
    }
}
