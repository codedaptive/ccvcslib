// codechi:test zut
use super::git_tracked_diff;
use super::staged_listing_tests::{outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply};
use std::path::Path;

#[test]
fn tracked_diff_uses_empty_input_only_for_unborn_head() {
    let unborn = || GitReply::Exit { status: Some(1), stderr: String::new(), args: vec![], signal: None };
    let head = &["-c", "diff.autoRefreshIndex=false", "rev-parse", "-q", "--verify", "HEAD^{commit}"][..];
    let tree = &["-c", "diff.autoRefreshIndex=false", "hash-object", "-t", "tree", "--stdin"][..];
    let diff = &["-c", "diff.autoRefreshIndex=false", "-c", "core.quotepath=off", "-c", "diff.suppressBlankEmpty=false",
        "diff", "--binary", "--no-color", "--no-ext-diff", "--no-textconv", "--no-renames", "--diff-algorithm=myers",
        "--unified=3", "--inter-hunk-context=0", "--no-indent-heuristic", "--src-prefix=a/", "--dst-prefix=b/", "abcd"][..];
    for (replies, args, expected) in [
        (vec![outside()], vec![head], Err(VcsError::Failed(VcsFailure::new("fatal: not a git repository", Some(128))))),
        (vec![GitReply::Unavailable], vec![head], Err(VcsError::Unavailable)),
        (vec![unborn(), outside()], vec![head, tree], Err(VcsError::NotAWorkingCopy)),
        (vec![unborn(), GitReply::Ok(b"abcd\n".to_vec()), GitReply::Ok(vec![])], vec![head, tree, diff], Ok(vec![])),
    ] {
        let run = script(replies);
        assert_eq!(git_tracked_diff(&run, Hook, Path::new("repo"), &[("KEY", None)], &[]), expected);
        let asked = run.asked();
        assert_eq!(asked.len(), args.len());
        for (call, expected) in asked.iter().zip(args) {
            let GitAsked::Reply(req) = call else { panic!("expected reply") };
            assert_eq!(req.args, expected);
            assert_eq!(req.env, [("KEY".into(), None)]);
            assert_eq!(req.limit, GitLimit::Bounded);
            assert_eq!(req.stdin, (expected == tree).then(Vec::new));
        }
    }
}
