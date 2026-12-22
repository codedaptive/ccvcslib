// codechi:test zut
use super::git_file_bytes_at_revision;
use ccvcslib_data::{GitEnvPolicy::Hook, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn file_bytes_at_revision_requests_and_answers() {
    let dir = Path::new("repo");
    let idle = ScriptedGitRun::new(vec![]);
    let id = Revision("abcd".into());
    for invalid in ["", "abc", "HEAD", "abcdg", "--all", &"a".repeat(65)] {
        assert_eq!(git_file_bytes_at_revision(&idle, Hook, dir, &Revision(invalid.into()), "file.txt"),
            Err(VcsError::Failed("not a revision id".into())), "{invalid}");
    }
    assert_eq!(git_file_bytes_at_revision(&idle, Hook, dir, &Revision("HEAD".into()), "-x"),
        Err(VcsError::Failed("not a revision id".into())));
    assert!(idle.asked().is_empty());
    for (path, object, reply, expected) in [
        ("-x", "abcd:./-x", GitReply::Ok(b"x\n".to_vec()), Ok(Some(b"x\n".to_vec()))),
        ("src/a", "abcd:./src/a", GitReply::Ok(vec![32, 255, 10]), Ok(Some(vec![32, 255, 10]))),
        ("src/a", "abcd:./src/a",
            GitReply::Exit { status: Some(128), stderr: "path does not exist in 'abcd'".into(), args: vec![], signal: None }, Ok(None)),
        ("src/a", "abcd:./src/a",
            GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_file_bytes_at_revision(&run, Hook, dir, &id, path), expected, "{path}");
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "-c", "core.quotePath=false", "show", object]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
