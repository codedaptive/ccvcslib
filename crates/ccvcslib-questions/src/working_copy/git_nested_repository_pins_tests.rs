// codechi:test zut
use crate::git_nested_repository_pins;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, NestedPin, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn nested_pins_reads_the_whole_index() {
    let dir = Path::new("repo/sub");
    for (row, reply, expected) in [
        (
            "listing",
            GitReply::Ok(b"100644 aaa 0\tfile\x00160000 bbb 0\tlib/core\0".to_vec()),
            Ok(vec![NestedPin { path: "lib/core".into(), revision: Revision("bbb".into()) }]),
        ),
        (
            "refused",
            GitReply::Exit { status: Some(128), stderr: "not a git repository".into(), args: vec![], signal: None },
            Err(VcsError::NotAWorkingCopy),
        ),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_nested_repository_pins(&run, Lifecycle, dir), expected, "{row}");
        let asked = run.asked();
        let [GitAsked::Reply(r)] = asked.as_slice() else { panic!("{row}: {asked:?}") };
        assert_eq!((&*r.cwd, r.policy, r.limit), (dir, Lifecycle, GitLimit::Bounded), "{row}");
        assert_eq!(r.args, ["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "--full-name", "--", ":/"], "{row}");
        assert_eq!(r.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ], "{row}");
        assert!(r.stdin.is_none() && r.control.is_none(), "{row}");
    }
}
