// codechi:test zut
use super::git_sibling_working_copies;
use ccvcslib_data::{GitEnvPolicy::Hook, Revision, SiblingWorkingCopy, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn sibling_working_copies_requests_and_answers() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (GitReply::Ok(b"worktree /a\nHEAD abcd\nbranch refs/heads/a\n\nworktree /b\nHEAD dcba\ndetached\n".to_vec()),
            Ok(vec![
                SiblingWorkingCopy { root: "/a".into(), revision: Some(Revision("abcd".into())), branch: Some("refs/heads/a".into()) },
                SiblingWorkingCopy { root: "/b".into(), revision: Some(Revision("dcba".into())), branch: None },
            ])),
        (GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_sibling_working_copies(&run, Hook, dir), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "worktree", "list", "--porcelain"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
