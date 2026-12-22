// codechi:test zut
use super::git_make_empty_working_copy;
use super::git_make_working_copy_at_tests::{invalid, ID};
use super::git_top_level_tests::{check, denied, refusal};
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::{Path, PathBuf};

#[test]
fn empty_copy() {
    let dir = Path::new("repo");
    let paths = vec![
        ("/cwd".into(), ScriptedPath::Folder(vec![])),
        ("/cwd/existing".into(), ScriptedPath::Folder(vec![])),
        ("/cwd/link".into(), ScriptedPath::Link("missing".into())),
    ];
    for (row, id, branch, into, error) in [
        ("revision", "abc", None, PathBuf::from("new"), "not a revision id"),
        ("short", ID, Some("feature"), "new".into(), "not a full ref name"),
        ("tag", ID, Some("refs/tags/x"), "new".into(), "not a branch ref"),
        ("empty branch", ID, Some("refs/heads/"), "new".into(), "not a branch ref"),
        ("option", ID, Some("refs/heads/-x"), "new".into(), "not a branch ref"),
        ("empty path", ID, None, "".into(), ": invalid input parameter"),
        ("existing", ID, None, "existing".into(), "into already exists"),
        ("dangling", ID, None, "link".into(), "into already exists"),
        ("parent", ID, Some("refs/heads/feature"), "missing/copy".into(), "into's parent does not exist"),
        ("encoding", ID, None, invalid(), "/cwd/\u{fffd} is not valid UTF-8"),
    ] {
        let files = ScriptedGitFiles::new(paths.clone(), None).with_cwd("/cwd".into());
        let run = ScriptedGitRun::new(vec![]);
        let result = git_make_empty_working_copy(&run, &files, GitEnvPolicy::Lifecycle, dir, &into, &Revision(id.into()), branch);
        assert_eq!(result, Err(VcsError::Failed(error.into())), "{row}");
        assert!(run.asked().is_empty(), "{row}");
    }
    let detached = ["worktree", "add", "--no-checkout", "--detach", "--", "/cwd/new", ID];
    let branch = ["worktree", "add", "--no-checkout", "-b", "topic", "--", "/cwd/new", ID];
    let head = "worktrees/new/HEAD";
    for (row, name, refs, args, reply, expected) in [
        ("detached", None, vec![head], &detached[..], GitReply::Ok(vec![]), Ok(())),
        ("branch", Some("refs/heads/topic"), vec!["refs/heads/topic", head], &branch, GitReply::Ok(vec![]), Ok(())),
        ("refused", None, vec![head], &detached, refusal(), Err(denied())),
    ] {
        let files = ScriptedGitFiles::new(paths.clone(), None).with_cwd("/cwd".into());
        let run = ScriptedGitRun::new(vec![
            GitScripted::LockPaths(Ok(vec!["HEAD.lock".into()])),
            GitScripted::LocksLeft(vec![]), GitScripted::Reply(Ok(reply)),
        ]);
        let result = git_make_empty_working_copy(&run, &files, GitEnvPolicy::Lifecycle, dir,
            Path::new("/cwd/new"), &Revision(ID.into()), name);
        assert_eq!(result, expected, "{row}");
        assert_eq!(files.asked(), [GitFilesAsked::Absolute("/cwd/new".into()),
            GitFilesAsked::Kind("/cwd/new".into(), false), GitFilesAsked::Kind("/cwd".into(), true)], "{row}");
        let [GitAsked::LockPaths(l), GitAsked::LocksLeftAfter(locks), GitAsked::Reply(req)] = &run.asked()[..]
            else { panic!("{row}") };
        assert_eq!(l.dir, dir, "{row}");
        assert_eq!(l.policy, GitEnvPolicy::Lifecycle, "{row}");
        assert!(!l.index && !l.config && !l.shallow && !l.config_worktree, "{row}");
        assert_eq!(l.refs, refs, "{row}");
        assert_eq!(locks, &[PathBuf::from("HEAD.lock")], "{row}");
        check(row, req, "repo", args, GitLimit::Unlimited, false);
    }
}
