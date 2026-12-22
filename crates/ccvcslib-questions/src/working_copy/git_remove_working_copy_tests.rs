// codechi:test zut
use super::git_make_working_copy_at_tests::invalid;
use super::git_remove_working_copy;
use super::git_top_level_tests::{check, denied, refusal};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun};
use std::path::{Path, PathBuf};

#[test]
fn remove() {
    let dir = Path::new("repo");
    for (row, copy, force, error) in [
        ("empty", PathBuf::new(), false, ": invalid input parameter"),
        ("forced empty", PathBuf::new(), true, ": invalid input parameter"),
        ("encoding", invalid(), false, "/cwd/\u{fffd} is not valid UTF-8"),
    ] {
        let files = ScriptedGitFiles::new(vec![], None).with_cwd("/cwd".into());
        let run = ScriptedGitRun::new(vec![]);
        let result = git_remove_working_copy(&run, &files, GitEnvPolicy::Lifecycle, dir, &copy, force);
        assert_eq!(result, Err(VcsError::Failed(error.into())), "{row}");
        assert!(run.asked().is_empty(), "{row}");
    }
    let target = if cfg!(windows) { "/cwd\\-copy" } else { "/cwd/-copy" };
    let plain = ["worktree", "remove", "--", target];
    let forced = ["worktree", "remove", "--force", "--", target];
    for (row, force, args, reply, expected) in [
        ("clean", false, &plain[..], GitReply::Ok(vec![]), Ok(())),
        ("dirty", false, &plain, refusal(), Err(denied())),
        ("forced", true, &forced, GitReply::Ok(vec![]), Ok(())),
    ] {
        let files = ScriptedGitFiles::new(vec![], None).with_cwd("/cwd".into());
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let answer = git_remove_working_copy(&run, &files, GitEnvPolicy::Lifecycle, dir, Path::new("-copy"), force);
        assert_eq!(answer, expected, "{row}");
        assert_eq!(files.asked(), [GitFilesAsked::Absolute("-copy".into())], "{row}");
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("{row}") };
        check(row, req, "repo", args, GitLimit::Unlimited, false);
    }
}
