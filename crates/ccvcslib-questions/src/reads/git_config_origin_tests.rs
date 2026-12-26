// codechi:test zut
use super::git_config_origin;
use ccvcslib_data::{ConfigScope::*, ConfigSetting, GitEnvPolicy, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::path::Path;

fn exit(status: i32, stderr: &str) -> GitReply {
    GitReply::Exit { status: Some(status), stderr: stderr.into(), args: vec![], signal: None }
}

fn check_reads(run: &ScriptedGitRun, count: usize) {
    let calls = run.asked();
    assert_eq!(calls.len(), count);
    for (i, call) in calls.iter().enumerate() {
        let GitAsked::Reply(request) = call else { panic!("{call:?}") };
        if i == 0 {
            assert_eq!(request.args, ["config", "--show-scope", "--show-origin", "-z", "--get", "example.key"]);
        } else {
            assert_eq!(request.args, ["rev-parse", "--show-toplevel"]);
        }
        assert_eq!(request.cwd, Path::new("sub"));
        assert_eq!(request.stdin, None);
        assert_eq!(request.policy, GitEnvPolicy::Hook);
        assert_eq!(request.limit, GitLimit::Bounded);
        assert!(request.control.is_none());
        assert_eq!(request.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
    }
}

#[test]
fn reads_setting_and_resolves_relative_origin() {
    let dir = Path::new("sub");
    for key in ["--global", "a.\0b", "a.\nb", "a.\rb"] {
        let run = ScriptedGitRun::new(vec![]);
        let files = ScriptedGitFiles::new(vec![], None);
        assert_eq!(git_config_origin(&run, &files, GitEnvPolicy::Hook, dir, key),
            Err(VcsError::Failed("not a config key".into())), "{key:?}");
        assert!(run.asked().is_empty() && files.asked().is_empty());
    }
    let relative = GitReply::Ok(b"local\0file:config\0one\ntwo\0".to_vec());
    let fallback = Ok(Some(ConfigSetting { scope: Local, origin: "base/sub/config".into(), value: "one\ntwo".into() }));
    let absolute = if cfg!(windows) { "C:/system" } else { "/system" };
    for (first, second, absolute_dir, expected) in [
        (GitReply::Ok(format!("system\0file:{absolute}\0\0").into_bytes()), None, false,
            Ok(Some(ConfigSetting { scope: System, origin: absolute.into(), value: String::new() }))),
        (GitReply::Ok(format!("global\0file:{absolute}\0g\0").into_bytes()), None, false,
            Ok(Some(ConfigSetting { scope: Global, origin: absolute.into(), value: "g".into() }))),
        (GitReply::Ok(format!("worktree\0file:{absolute}\0w\0").into_bytes()), None, false,
            Ok(Some(ConfigSetting { scope: Worktree, origin: absolute.into(), value: "w".into() }))),
        (relative.clone(), Some(GitReply::Ok(b"top\n".to_vec())), false,
            Ok(Some(ConfigSetting { scope: Local, origin: "top/config".into(), value: "one\ntwo".into() }))),
        (relative.clone(), Some(exit(128, "fatal: this operation must be run in a work tree")), true, fallback.clone()),
        (relative.clone(), Some(exit(128, "fatal: not a git repository")), true, fallback.clone()),
        (relative.clone(), Some(exit(128, "fatal: gitfile does not point to a valid repository: C:/x/.git")), true, fallback.clone()),
        (relative.clone(), Some(exit(128, "fatal: bad ref")), false,
            Err(VcsError::Failed(VcsFailure::new("fatal: bad ref", Some(128))))),
        (relative, Some(GitReply::Ok(b"\n".to_vec())), false, Err(VcsError::Failed("empty answer".into()))),
        (exit(1, ""), None, false, Ok(None)),
        (exit(1, "bad key"), None, false, Err(VcsError::Failed(VcsFailure::new("bad key", Some(1))))),
        (exit(129, "unknown option"), None, false, Err(VcsError::Failed(VcsFailure::new("unknown option", Some(129))))),
        (GitReply::NotAWorkingCopy, None, false, Err(VcsError::NotAWorkingCopy)),
    ] {
        let replies = [Some(first), second];
        let run = ScriptedGitRun::new(replies.iter().flatten().cloned().map(|r| GitScripted::Reply(Ok(r))).collect());
        let files = ScriptedGitFiles::new(vec![], None).with_cwd("base".into());
        assert_eq!(git_config_origin(&run, &files, GitEnvPolicy::Hook, dir, "example.key"), expected, "{replies:?}");
        check_reads(&run, if replies[1].is_some() { 2 } else { 1 });
        let asked = if absolute_dir { vec![GitFilesAsked::Absolute("sub".into())] } else { vec![] };
        assert_eq!(files.asked(), asked);
    }
    for record in [
        b"local\0file:path\0".as_slice(), b"command\0file:path\0v\0", b"local\0other:path\0v\0",
        b"local\0file:path\0\xff\0", b"local\0file:\xff\0v\0",
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(GitReply::Ok(record.to_vec())))]);
        let files = ScriptedGitFiles::new(vec![], None);
        let result = git_config_origin(&run, &files, GitEnvPolicy::Hook, dir, "example.key");
        assert!(matches!(result, Err(VcsError::Failed(_))), "{record:?}");
        check_reads(&run, 1);
    }
}
