// codechi:test zut
use super::git_commit_with_hooks_tests::check_hooks;
use crate::git_commit_with_hooks_signed_if_configured;
use ccvcslib_data::{CommitHook, GitEnvPolicy::{Hook, Lifecycle}, Person, Revision, SignedHookedCommit, VcsError};
use ccvcslib_run_api::{GitReply, ScriptedGitFiles, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_commit_with_hooks_signed_if_configured_refuses_before_any_run() {
    let id = Revision("1111111111111111111111111111111111111111".into());
    let short = Revision("abc".into());
    let bad = Person { name: "a<b".into(), email: "e@x".into(), date: "1 +0000".into() };
    for (case, tree, parents, message, author, committer, error) in [
        ("tree", &short, vec![], "m", None, None, "not a revision id"),
        ("parent", &id, vec![short.clone()], "m", None, None, "not a revision id"),
        ("message", &id, vec![], "m\0", None, None, "message contains NUL"),
        ("author", &id, vec![], "m", Some(&bad), None, "GIT_AUTHOR_NAME holds a character git cannot record: \"a<b\""),
        ("committer", &id, vec![], "m", None, Some(&bad), "GIT_COMMITTER_NAME holds a character git cannot record: \"a<b\""),
    ] {
        let run = ScriptedGitRun::new(vec![]);
        let files = ScriptedGitFiles::new(vec![], None);
        let answer = git_commit_with_hooks_signed_if_configured(
            &run, &files, Lifecycle, Path::new("repo"), tree, &parents, message, author, committer,
        );
        assert_eq!(answer, Err(VcsError::Failed(error.into())), "{case}");
        assert!(run.asked().is_empty() && files.asked().is_empty(), "{case}");
    }
}

#[test]
fn git_commit_with_hooks_signed_if_configured_outcomes() {
    use SignedHookedCommit::{Committed, Refused, SigningFailed};
    for (sign, exit, signing, expected) in [
        (false, 0, None, Committed { commit: Revision("d".repeat(40)), message: " m\nnext".into(), signed: false }),
        (true, 0, Some(GitReply::Ok(vec![b'e'; 40])),
            Committed { commit: Revision("e".repeat(40)), message: " m\nnext".into(), signed: true }),
        (true, 17, None, Refused { hook: CommitHook::PreCommit, exit: 17, output: "out\nerr\n".into() }),
        (true, 0, Some(GitReply::Exit { status: Some(128), stderr: "no key\n".into(), args: vec![], signal: None }),
            SigningFailed { output: "no key\n".into() }),
    ] {
        check_hooks(Some(sign), exit, signing, |run, files, tree, parents, author| {
            assert_eq!(git_commit_with_hooks_signed_if_configured(run, files, Hook, Path::new("repo"),
                tree, parents, " m\nnext", Some(author), None), Ok(expected));
        });
    }
}
