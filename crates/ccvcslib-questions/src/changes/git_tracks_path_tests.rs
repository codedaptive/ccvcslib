// codechi:test zut
use super::git_tracks_path;
use super::staged_listing_tests::{outside, script};
use ccvcslib_run_api::GitAsked;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn tracks_path_requests_and_answers() {
    for path in ["", "/x", "a//b", "a/.", "../a", "x/", "a\0b"] {
        let run = script(vec![]);
        let Err(VcsError::Failed(error)) = git_tracks_path(&run, Hook, Path::new("repo"), path) else { panic!("{path:?}") };
        assert!(error.message.contains(&format!("{path:?}")));
        assert!(run.asked().is_empty());
    }
    for (reply, expected) in [
        (GitReply::Ok(vec![]), Ok(false)),
        (GitReply::Ok(b"-a*/b\0".to_vec()), Ok(true)),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_tracks_path(&run, Hook, Path::new("repo"), "-a*"), expected);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("expected one reply") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "--cached", "--", "-a*"]);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_LITERAL_PATHSPECS".into(), Some("1".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}
