// codechi:test zut
use super::git_commit_details_tests::check_commit_reads;
use crate::git_commit_signature;
use ccvcslib_data::{CommitSignature, GitEnvPolicy::Lifecycle, Revision, SignatureVerdict, VcsError};
use ccvcslib_run_api::{scripted_output, GitAsked, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_commit_signature_requests_and_answers() {
    let ask = |run: &ScriptedGitRun, id: &str| git_commit_signature(run, Lifecycle, Path::new("repo"), &Revision(id.into()));
    let run = ScriptedGitRun::new(vec![]);
    assert_eq!(ask(&run, "abcd"), Err(VcsError::Failed("not a revision id".into())));
    assert!(run.asked().is_empty());
    let id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let batch = |s: &str| GitReply::Ok(format!("{id} {s}\n").into_bytes());
    let signed = batch("commit 10\ngpgsig x\n\n");
    let no_verdict = || scripted_output(0, b"N\0\0\n", b"missing");
    let bare = |verdict| Ok(CommitSignature { verdict, signer: None, key: None });
    let exit = GitReply::Exit { status: Some(128), args: vec![], signal: None, stderr: "bad".into() };
    for (reply, output, expected) in [
        (exit, None, Err((false, Some(128)))),
        (batch("tag 0\n"), None, Err((false, None))),
        (signed.clone(), Some(scripted_output(2, b"", b"bad")), Err((false, Some(2)))),
        (signed.clone(), Some(scripted_output(128, b"", b"fatal: not a git repository")), Err((true, None))),
        (batch("commit 8\ntree t\n\n"), Some(no_verdict()), bare(SignatureVerdict::Unsigned)),
        (signed.clone(), Some(no_verdict()), bare(SignatureVerdict::CannotCheck("missing".into()))),
        (signed, Some(scripted_output(0, b"G\0Amy\0key\n", b"")), Ok(CommitSignature {
            verdict: SignatureVerdict::Good, signer: Some("Amy".into()), key: Some("key".into()),
        })),
    ] {
        let mut script = vec![GitScripted::Reply(Ok(reply))];
        script.extend(output.map(|out| GitScripted::Output(Ok(out))));
        let count = script.len();
        let run = ScriptedGitRun::new(script);
        assert_eq!(ask(&run, id).map_err(|e| match e {
            VcsError::Failed(f) => (false, f.exit_status),
            VcsError::NotAWorkingCopy => (true, None),
            _ => panic!(),
        }), expected);
        let asked = run.asked();
        assert_eq!(asked.len(), count);
        check_commit_reads(&asked, id);
        if count == 2 {
            let GitAsked::Output(log) = &asked[1] else { panic!() };
            assert_eq!(log.args, ["-c", "diff.autoRefreshIndex=false", "log", "-1", "--no-walk",
                "--no-show-signature", "--format=%G?%x00%GS%x00%GK", "--end-of-options", id, "--"]);
            assert_eq!(log.stdin, None);
        }
    }
}
