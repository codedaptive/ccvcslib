// codechi:test zut
use crate::git_replay_usage;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, ReplayUsage, VcsError};
use ccvcslib_run_api::{scripted_output, GitAsked, GitLimit, GitScripted, ScriptedGitRun};
use std::path::Path;
use std::sync::Mutex;

pub(super) static PROBES: Mutex<()> = Mutex::new(());

#[test]
fn git_replay_usage_caches_only_successful_probes() {
    let _guard = PROBES.lock().unwrap();
    let ask = |run: &ScriptedGitRun| git_replay_usage(run, Lifecycle, Path::new("repo"));
    let run = ScriptedGitRun::new(vec![GitScripted::Program(Err(VcsError::Unavailable))]);
    assert_eq!(ask(&run), Err(VcsError::Unavailable));
    assert!(matches!(&run.asked()[..], [GitAsked::Program]));
    for (path, output, expected) in [
        ("usage-present", scripted_output(129, b"", b"git replay --ref-action"), ReplayUsage::Present { ref_action: true }),
        ("usage-missing", scripted_output(1, b"", b"'replay' is not a git command"), ReplayUsage::Missing),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Program(Ok(path.into())), GitScripted::Output(Ok(output)),
            GitScripted::Program(Ok(path.into()))]);
        assert_eq!(ask(&run), Ok(expected));
        assert_eq!(git_replay_usage(&run, Lifecycle, Path::new("other")), Ok(expected));
        let [GitAsked::Program, GitAsked::Output(req), GitAsked::Program] = &run.asked()[..] else { panic!() };
        assert_eq!(req.cwd, Path::new("repo"));
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "replay", "-h"]);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())), ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
        ]);
    }
    let run = ScriptedGitRun::new(vec![
        GitScripted::Program(Ok("usage-retry".into())), GitScripted::Output(Ok(scripted_output(2, b"", b"bad"))),
        GitScripted::Program(Ok("usage-retry".into())), GitScripted::Output(Ok(scripted_output(0, b"git replay", b""))),
    ]);
    assert!(matches!(ask(&run), Err(VcsError::Failed(f)) if f.exit_status == Some(2)));
    assert_eq!(ask(&run), Ok(ReplayUsage::Present { ref_action: false }));
    assert!(matches!(&run.asked()[..], [GitAsked::Program, GitAsked::Output(_), GitAsked::Program, GitAsked::Output(_)]));
}
