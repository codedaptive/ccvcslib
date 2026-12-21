// codechi:test zut
use super::git_file_kind_settings;
use ccvcslib_data::{GitEnvPolicy::Hook, FileKindSettings, VcsFailure, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;

#[test]
fn file_kind_settings_requests_and_answers() {
    let dir = Path::new("repo");
    for (reply, expected) in [
        (GitReply::Ok(b"core.filemode\ntrue\0core.filemode\nfalse\0core.symlinks\ntrue\0".to_vec()),
            Ok(FileKindSettings { file_mode: false, symlinks: true })),
        (GitReply::Exit { status: Some(1), stderr: String::new(), args: vec![], signal: None },
            Ok(FileKindSettings { file_mode: true, symlinks: !cfg!(windows) })),
        (GitReply::Exit { status: Some(128), stderr: "bad boolean".into(), args: vec![], signal: None },
            Err(VcsError::Failed(VcsFailure::new("bad boolean", Some(128))))),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_file_kind_settings(&run, Hook, dir), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "config", "-z", "--type=bool",
            "--get-regexp", r"^core\.(filemode|symlinks)$"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
}
