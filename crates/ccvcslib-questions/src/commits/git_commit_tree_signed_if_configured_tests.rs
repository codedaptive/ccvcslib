// codechi:test zut
use super::git_commit_tree_tests::{check_commit, check_refusals};
use crate::git_commit_tree_signed_if_configured;
use ccvcslib_data::{GitEnvPolicy, Person, Revision, SignedCommitOutcome, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn signed_tree_requests_and_answers() {
    let dir = Path::new("repo");
    check_refusals(|run, tree, parents, msg, a, c| {
        git_commit_tree_signed_if_configured(run, GitEnvPolicy::Hook, dir, tree, parents, msg, a, c)
    });
    let author = Person { name: "Alice".into(), email: "a@example.org".into(), date: "1234567890 +0100".into() };
    let parents = [Revision("b".repeat(40)), Revision("c".repeat(40))];
    let exit = |status, signal| GitReply::Exit { status, signal, args: vec![], stderr: "refused\n".into() };
    let yes = GitReply::Ok(b"true\0".to_vec());
    let plain = GitReply::Ok(vec![b'd'; 40]);
    let unsigned = Ok(SignedCommitOutcome::Committed { commit: Revision("d".repeat(40)), signed: false });
    let refused = Err(VcsError::Failed(VcsFailure::new("refused", Some(128))));
    let mut killed = VcsFailure::new("refused", None);
    killed.signal = Some(15);
    for (replies, expected) in [
        (vec![exit(Some(1), None), plain.clone()], unsigned.clone()),
        (vec![GitReply::Ok(b"false\0".to_vec()), plain.clone()], unsigned),
        (vec![exit(Some(128), None)], refused.clone()),
        (vec![GitReply::Ok(b"bad".to_vec())], Err(VcsError::Failed("commit.gpgsign record not readable: \"bad\"".into()))),
        (vec![GitReply::Unavailable], Err(VcsError::Unavailable)),
        (vec![yes.clone(), exit(Some(128), None)], refused),
        (vec![yes.clone(), plain.clone(), GitReply::Ok(vec![b'e'; 64])],
            Ok(SignedCommitOutcome::Committed { commit: Revision("e".repeat(64)), signed: true })),
        (vec![yes.clone(), plain.clone(), exit(Some(128), None)],
            Ok(SignedCommitOutcome::SigningFailed { output: "refused\n".into() })),
        (vec![yes.clone(), plain.clone(), exit(None, Some(15))], Err(VcsError::Failed(killed))),
        (vec![yes.clone(), plain.clone(), GitReply::Unavailable], Err(VcsError::Unavailable)),
        (vec![yes, plain, GitReply::Ok(b"x".to_vec())],
            Err(VcsError::Failed("commit-tree answered no commit id: \"x\"".into()))),
    ] {
        let count = replies.len();
        let run = ScriptedGitRun::new(replies.into_iter().map(|reply| GitScripted::Reply(Ok(reply))).collect());
        let answer = git_commit_tree_signed_if_configured(&run, GitEnvPolicy::Hook, dir, &Revision("a".repeat(40)),
            &parents, " m\nnext", Some(&author), None);
        assert_eq!(answer, expected);
        let asked = run.asked();
        assert_eq!(asked.len(), count);
        let [GitAsked::Reply(config), writes @ ..] = &asked[..] else { panic!("expected config first") };
        assert_eq!(config.cwd, dir);
        assert_eq!(config.policy, GitEnvPolicy::Hook);
        assert_eq!(config.args, ["-c", "diff.autoRefreshIndex=false", "config", "-z", "--type=bool", "--get", "commit.gpgsign"]);
        assert_eq!(config.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
        assert_eq!(config.stdin, None);
        assert_eq!(config.limit, GitLimit::Bounded);
        assert!(config.control.is_none());
        match writes {
            [] => (),
            [GitAsked::Reply(req)] => check_commit(req, "--no-gpg-sign", GitLimit::Bounded),
            [GitAsked::Reply(req), GitAsked::Signing(sign)] => {
                check_commit(req, "--no-gpg-sign", GitLimit::Bounded);
                check_commit(sign, "-S", GitLimit::BoundedWrite);
            }
            _ => panic!("wrong commit sequence: {writes:?}"),
        }
    }
}
