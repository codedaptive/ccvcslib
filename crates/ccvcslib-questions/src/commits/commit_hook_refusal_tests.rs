// codechi:test zut
use super::commit_hook_refusal;
use ccvcslib_data::{CommitHook, GitEnvPolicy::Lifecycle, HooksRun, VcsError};
use ccvcslib_run_api::{scripted_output, GitAsked, GitLimit, GitScripted, ScriptedGitRun};
use ccvcslib_text::index_env_pairs;
use std::path::Path;

#[test]
fn commit_hook_refusal_contract() {
    let args = ["hook", "run", "--ignore-missing", "commit-msg", "--", "/msg"];
    for (case, output) in [
        ("pass", Ok(scripted_output(0, b"ok", b""))),
        ("refuse", Ok(scripted_output(17, b"out\xff", b"err\xff"))),
        ("error", Err(VcsError::Unavailable)),
        #[cfg(unix)]
        ("signal", Ok({
            use std::os::unix::process::ExitStatusExt;
            std::process::Output { status: std::process::ExitStatus::from_raw(9), ..scripted_output(0, b"", b"") }
        })),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Output(output)]);
        let result = commit_hook_refusal(&run, Lifecycle, Path::new("repo"), CommitHook::CommitMsg, &args, &index_env_pairs("/idx"));
        match (case, result) {
            ("pass", Ok(None)) | ("error", Err(VcsError::Unavailable)) => (),
            ("refuse", Ok(Some(HooksRun::Refused { hook: CommitHook::CommitMsg, exit: 17, output }))) => {
                assert_eq!(output, "out�err�");
            }
            ("signal", Err(VcsError::Failed(failure))) => {
                assert_eq!(failure.message, "hook run ended with no exit code");
                assert_eq!(failure.args, args);
                assert_eq!(failure.signal, Some(9));
                assert_eq!(failure.exit_status, None);
            }
            _ => panic!("{case}"),
        }
        let [GitAsked::Hook(req)] = &run.asked()[..] else { panic!("{case}") };
        assert_eq!(req.args, args, "{case}");
        assert_eq!(req.cwd, Path::new("repo"), "{case}");
        assert_eq!(req.policy, Lifecycle, "{case}");
        assert_eq!(req.limit, GitLimit::Unlimited, "{case}");
        assert!(req.stdin.is_none() && req.control.is_none(), "{case}");
        assert_eq!(req.env, [
            ("GIT_INDEX_FILE".into(), Some("/idx".into())),
            ("GIT_CONFIG_COUNT".into(), Some("1".into())),
            ("GIT_CONFIG_KEY_0".into(), Some("core.splitIndex".into())),
            ("GIT_CONFIG_VALUE_0".into(), Some("false".into())),
        ], "{case}");
    }
}
