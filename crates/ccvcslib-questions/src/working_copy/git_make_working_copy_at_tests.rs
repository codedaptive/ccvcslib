// codechi:test zut
use super::git_make_working_copy_at;
use super::git_top_level_tests::{check, denied, refusal, TOP};
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::{Path, PathBuf};

pub(super) const ID: &str = "1234567890123456789012345678901234567890";

#[cfg(unix)]
pub(super) fn invalid() -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::OsStr::from_bytes(b"/cwd/\xff").into()
}

#[cfg(windows)]
pub(super) fn invalid() -> PathBuf {
    use std::os::windows::ffi::OsStringExt;
    std::ffi::OsString::from_wide(&[47, 99, 119, 100, 47, 0xd800]).into()
}

pub(super) const COPY: &str = if cfg!(windows) { "/cwd\\copy" } else { "/cwd/copy" };

type CopyAt = fn(&ScriptedGitRun, &ScriptedGitFiles, GitEnvPolicy, &Path, &Revision, &Path) -> Result<(), VcsError>;

pub(super) fn copy_cases(copy: CopyAt, clone: &[&str]) {
    let dir = Path::new("sub");
    let paths = vec![
        ("/cwd/existing".into(), ScriptedPath::Folder(vec!["keep".into()])),
        ("/cwd/link".into(), ScriptedPath::Link("missing".into())),
    ];
    for (row, tree, id, into, error) in [
        ("revision", paths.clone(), "HEAD", PathBuf::from("copy"), "not a revision id"),
        ("empty", paths.clone(), ID, "".into(), ": invalid input parameter"),
        ("existing", paths.clone(), ID, "/cwd/existing".into(), "/cwd/existing already exists"),
        ("dangling", paths.clone(), ID, "/cwd/link".into(), "/cwd/link already exists"),
        ("root", vec![], ID, "/".into(), "/ has no parent folder"),
        ("implicit root", paths.clone(), ID, "/".into(), "/ already exists"),
        ("encoding", paths, ID, invalid(), "/cwd/\u{fffd} is not valid UTF-8"),
    ] {
        let files = ScriptedGitFiles::new(tree, None).with_cwd("/cwd".into());
        let run = ScriptedGitRun::new(vec![]);
        let result = copy(&run, &files, GitEnvPolicy::Lifecycle, dir, &Revision(id.into()), &into);
        assert_eq!(result, Err(VcsError::Failed(error.into())), "{row}");
        assert!(run.asked().is_empty(), "{row}");
        assert!(files.asked().iter().all(|a| matches!(a, GitFilesAsked::Absolute(_) | GitFilesAsked::Kind(_, false))), "{row}");
    }
    let ok = GitReply::Ok(vec![]);
    let top = GitReply::Ok(b"/repo\n".to_vec());
    for (row, replies, expected) in [
        ("top", vec![refusal()], Err(denied())),
        ("clone", vec![top.clone(), refusal()], Err(denied())),
        ("checkout", vec![top.clone(), ok.clone(), refusal()], Err(denied())),
        ("success", vec![top, ok.clone(), ok], Ok(())),
    ] {
        let count = replies.len();
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        let files = ScriptedGitFiles::new(vec![], None).with_cwd("/cwd".into());
        let answer = copy(&run, &files, GitEnvPolicy::Lifecycle, dir, &Revision("abcd".into()), Path::new("copy"));
        assert_eq!(files.asked(), [GitFilesAsked::Absolute("copy".into()), GitFilesAsked::Kind(COPY.into(), false)], "{row}");
        assert_eq!(answer, expected, "{row}");
        assert_eq!(run.asked().len(), count, "{row}");
        let checkout = ["-c", "core.autocrlf=false", "-c", "advice.detachedHead=false", "checkout", "--quiet", "--detach", "abcd"];
        let runs = [("sub", TOP, GitLimit::Bounded), ("/cwd", clone, GitLimit::Unlimited),
                    ("/cwd/copy", &checkout, GitLimit::Unlimited)];
        for (asked, (cwd, args, limit)) in run.asked().iter().zip(runs) {
            let GitAsked::Reply(req) = asked else { panic!("{row}") };
            check(row, req, cwd, args, limit, false);
        }
    }
}

#[test]
fn shared_copy() {
    copy_cases(git_make_working_copy_at, &["clone", "--quiet", "--shared", "--no-checkout", "--", "/repo", COPY]);
}
