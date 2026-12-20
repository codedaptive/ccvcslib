// codechi:test zut
use super::git_listing_size;
use ccvcslib_data::{GitEnvPolicy::Hook, Listing, Revision, VcsError};
use ccvcslib_run_api::{scripted_output, GitAsked, GitLimit, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn listing_size_requests_and_answers() {
    let dir = Path::new("repo");
    let a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let idle = ScriptedGitRun::new(vec![]);
    for (listing, message) in [
        (Listing::LogWithPatches { base: Revision("abcd".into()), tip: Revision(b.into()), paths: vec![] }, "not a revision id"),
        (Listing::Diff { from: Revision(a.into()), to: Revision("HEAD".into()), paths: vec![] }, "not a revision id"),
        (Listing::LogWithPatches { base: Revision(a.into()), tip: Revision("--all".into()), paths: vec![] }, "not a revision id"),
        (Listing::Diff { from: Revision("a".repeat(41)), to: Revision(b.into()), paths: vec![] }, "not a revision id"),
        (Listing::LogWithPatches { base: Revision(a.into()), tip: Revision(b.into()), paths: vec!["--output=x".into()] }, "not a usable path"),
        (Listing::Diff { from: Revision(a.into()), to: Revision(b.into()), paths: vec!["-p".into()] }, "not a usable path"),
        (Listing::LogWithPatches { base: Revision("abcd".into()), tip: Revision(a.into()), paths: vec![] }, "not a revision id"),
        (Listing::Diff { from: Revision("a".repeat(41)), to: Revision(a.into()), paths: vec![] }, "not a revision id"),
        (Listing::LogWithPatches { base: Revision(a.into()), tip: Revision(a.into()), paths: vec!["--output=x".into()] }, "not a usable path"),
        (Listing::Diff { from: Revision(a.into()), to: Revision(a.into()), paths: vec!["-p".into()] }, "not a usable path"),
        (Listing::DiffToWorkingCopy { paths: vec!["-x".into()] }, "not a usable path"),
        (Listing::DiffToWorkingCopy { paths: vec!["--all".into()] }, "not a usable path"),
        (Listing::DiffToWorkingCopy { paths: vec!["a\0b".into()] }, "not a usable path"),
    ] {
        assert_eq!(git_listing_size(&idle, Hook, dir, listing), Err(VcsError::Failed(message.into())));
        assert!(idle.asked().is_empty());
    }
    for (listing, tail) in [
        (Listing::Status, vec!["-c", "color.status=never", "status", "--long"]),
        (Listing::LogWithPatches { base: Revision(a.into()), tip: Revision(b.into()), paths: vec!["*".into()] },
            vec!["log", "-p", "--no-color", "--no-ext-diff", "--end-of-options",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa..bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "--", "*"]),
        (Listing::Diff { from: Revision(a.into()), to: Revision(b.into()), paths: vec![] },
            vec!["diff", "--no-color", "--no-ext-diff", "--end-of-options", a, b, "--"]),
        (Listing::DiffToWorkingCopy { paths: vec!["a b".into()] },
            vec!["diff", "--no-color", "--no-ext-diff", "HEAD", "--", "a b"]),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Counted(Ok((scripted_output(0, &[], &[]).status, 42, vec![])))]);
        assert_eq!(git_listing_size(&run, Hook, dir, listing), Ok(42));
        let asked = run.asked();
        let [GitAsked::Counted(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args[..5], ["--no-pager", "-c", "color.ui=never", "-c", "diff.autoRefreshIndex=false"]);
        assert_eq!(req.args[5..], tail);
        assert_eq!(req.env, [
            ("GIT_LITERAL_PATHSPECS".into(), Some("1".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
    let status = scripted_output(128, &[], &[]).status;
    for (reply, expected) in [
        (Ok((status, 42, b"not a git repository".to_vec())), VcsError::NotAWorkingCopy),
        (Err(VcsError::Unavailable), VcsError::Unavailable),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Counted(reply)]);
        assert_eq!(git_listing_size(&run, Hook, dir, Listing::Status), Err(expected));
    }
    let run = ScriptedGitRun::new(vec![GitScripted::Counted(Ok((status, 42, b"bad\n".to_vec())))]);
    let Err(VcsError::Failed(failure)) = git_listing_size(&run, Hook, dir, Listing::Status) else { panic!() };
    assert_eq!(failure.message, "bad");
    assert_eq!(failure.exit_status, Some(128));
    assert_eq!(failure.args, ["--no-pager", "-c", "color.ui=never", "-c", "diff.autoRefreshIndex=false",
        "-c", "color.status=never", "status", "--long"]);
}
