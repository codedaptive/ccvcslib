// codechi:test zut
use super::git_make_repository;
use super::git_top_level_tests::{check, denied, refusal};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::{Path, PathBuf};

#[test]
fn init() {
    let hooks = if cfg!(windows) { "core.hooksPath=NUL" } else { "core.hooksPath=/dev/null" };
    let ok = GitReply::Ok(vec![]);
    for (row, armed, existing, lock, reply, answer) in [
        ("unarmed", false, true, None, refusal(), Err(denied())),
        ("fresh", true, false, None, ok.clone(), Ok(())),
        ("reinit", true, true, Some(Ok(vec![PathBuf::from("config.lock")])), ok.clone(), Ok(())),
        ("unreadable", true, true, Some(Err(VcsError::NotAWorkingCopy)), ok, Ok(())),
        ("missing", false, false, None, GitReply::NotAWorkingCopy, Err(VcsError::NotAWorkingCopy)),
    ] {
        let paths = if existing { vec![("repo/.git".into(), ScriptedPath::Folder(vec![]))] } else { vec![] };
        let files = ScriptedGitFiles::new(paths, None).with_cwd("/cwd".into());
        let mut script = vec![GitScripted::Armed(armed)];
        script.extend(lock.map(GitScripted::LockPaths));
        script.extend([GitScripted::LocksLeft(vec![]), GitScripted::Reply(Ok(reply))]);
        let run = ScriptedGitRun::new(script);
        assert_eq!(git_make_repository(&run, &files, GitEnvPolicy::Lifecycle, Path::new("repo")), answer, "{row}");
        let kinds = if armed { vec![GitFilesAsked::Kind("repo/.git".into(), false)] } else { vec![] };
        assert_eq!(files.asked(), kinds, "{row}");
        let [GitAsked::Armed, middle @ .., GitAsked::LocksLeftAfter(paths), GitAsked::Reply(req)] = &run.asked()[..]
            else { panic!("{row}") };
        if armed && existing {
            let [GitAsked::LockPaths(l)] = middle else { panic!("{row}") };
            assert_eq!(l.dir, Path::new("repo"), "{row}");
            assert_eq!(l.policy, GitEnvPolicy::Lifecycle, "{row}");
            assert!(l.config && !l.index && !l.shallow && !l.config_worktree && l.refs.is_empty(), "{row}");
        } else {
            assert!(middle.is_empty(), "{row}");
        }
        if row == "reinit" {
            assert_eq!(paths, &[PathBuf::from("config.lock")], "{row}");
        } else {
            assert!(paths.is_empty(), "{row}");
        }
        check(row, req, "repo", &["-c", hooks, "init", "-q"], GitLimit::Unlimited, false);
    }
}
