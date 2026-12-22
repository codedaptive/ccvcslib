use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::GitLimit;
use std::path::Path;

pub(super) fn assert_read(run: &ccvcslib_run_api::ScriptedGitRun, dir: &Path, args: &[&str]) {
    use ccvcslib_run_api::GitAsked;
    let calls = run.asked();
    let [GitAsked::Reply(request)] = calls.as_slice() else { panic!("{calls:?}") };
    assert_eq!(request.cwd, dir);
    assert_eq!(request.args[..2], ["-c", "diff.autoRefreshIndex=false"]);
    assert_eq!(&request.args[2..], args);
    assert_eq!(request.policy, GitEnvPolicy::Hook);
    assert_eq!(request.env, [
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
        ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
    ]);
    assert_eq!(request.limit, GitLimit::Bounded);
    assert!(request.stdin.is_none() && request.control.is_none());
}
