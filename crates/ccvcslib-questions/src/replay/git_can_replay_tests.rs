// codechi:test zut
use super::git_replay_usage_tests::PROBES;
use crate::git_can_replay;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError};
use ccvcslib_run_api::{scripted_output, GitAsked, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn git_can_replay_requests_and_answers() {
    let _guard = PROBES.lock().unwrap();
    let ask = |run: &ScriptedGitRun| git_can_replay(run, Lifecycle, Path::new("repo"));
    let run = ScriptedGitRun::new(vec![GitScripted::Program(Err(VcsError::Unavailable))]);
    assert_eq!(ask(&run), Err(VcsError::Unavailable));
    assert!(matches!(&run.asked()[..], [GitAsked::Program]));
    for (path, code, text, expected) in [
        ("can-present", 0, "git replay", Ok(true)),
        ("can-missing", 1, "'replay' is not a git command", Ok(false)),
        ("can-failed", 2, "error", Err(Some(2))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Program(Ok(path.into())),
            GitScripted::Output(Ok(scripted_output(code, text.as_bytes(), b"")))]);
        assert_eq!(ask(&run).map_err(|e| match e { VcsError::Failed(f) => f.exit_status, _ => panic!() }), expected);
        let [GitAsked::Program, GitAsked::Output(req)] = &run.asked()[..] else { panic!() };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "replay", "-h"]);
        assert_eq!(req.cwd, Path::new("repo"));
        assert_eq!(req.policy, Lifecycle);
    }
}
