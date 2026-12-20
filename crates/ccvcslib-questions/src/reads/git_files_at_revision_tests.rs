// codechi:test zut
use super::git_files_at_revision;
use ccvcslib_data::{GitEnvPolicy::Hook, Revision, RevisionEntry, RevisionEntryKind, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn files_at_revision_requests_and_answers() {
    let dir = Path::new("repo");
    let idle = ScriptedGitRun::new(vec![]);
    for invalid in ["", "abc", "HEAD", "abcdg", "--all", "HEAD:src", &"a".repeat(65)] {
        assert_eq!(git_files_at_revision(&idle, Hook, dir, &Revision(invalid.into())),
            Err(VcsError::Failed("not a revision id".into())), "{invalid}");
    }
    assert!(idle.asked().is_empty());
    for (reply, expected) in [
        (GitReply::Ok(b"100755 blob face\tsrc/a\0".to_vec()),
            Ok(vec![RevisionEntry::new(RevisionEntryKind::ExecutableFile, "face", "src/a")])),
        (GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_files_at_revision(&run, Hook, dir, &Revision("abcd".into())), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "ls-tree", "-r", "-z", "--full-tree", "abcd"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
