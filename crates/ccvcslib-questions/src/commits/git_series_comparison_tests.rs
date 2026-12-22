// codechi:test zut
use crate::git_series_comparison;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, Revision, SeriesRange, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_series_comparison_requests_and_answers() {
    let range = |base: &str, tip: &str| SeriesRange { base: Revision(base.into()), tip: Revision(tip.into()) };
    let ids = ["aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
               "cccccccccccccccccccccccccccccccccccccccc", "dddddddddddddddddddddddddddddddddddddddd"];
    let ask = |run: &ScriptedGitRun, [a, b, c, d]: [&str; 4]| {
        git_series_comparison(run, Lifecycle, Path::new("repo"), range(a, b), range(c, d))
    };
    let [a, b, c, d] = ids;
    for invalid in [
        ["abcd", b, c, d], [a, "abcd", c, d], [a, b, "abcd", d], [a, b, c, "abcd"],
        ["abcd", a, a, a], [a, "HEAD", a, a], [a, a, "--creation-factor=1", a], [a, a, a, ""],
        [a, &format!("{a}..{b}"), a, a], [a, a, a, &"a".repeat(41)],
    ] {
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(ask(&run, invalid), Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    for (reply, expected) in [
        (GitReply::Ok(b"1: \xff\n".to_vec()), Ok("1: \u{fffd}\n".into())),
        (GitReply::Exit { status: Some(128), args: vec![], stderr: "bad".into(), signal: None }, Err(Some(128))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(ask(&run, ids).map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args[12..], ["range-diff", "--no-color", "--end-of-options",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa..bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "cccccccccccccccccccccccccccccccccccccccc..dddddddddddddddddddddddddddddddddddddddd"]);
        assert_eq!(req.env, [
            ("GIT_DIFF_OPTS".into(), Some("".into())),
            ("GIT_CONFIG_COUNT".into(), Some("0".into())),
            ("GIT_ATTR_NOSYSTEM".into(), Some("1".into())),
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
