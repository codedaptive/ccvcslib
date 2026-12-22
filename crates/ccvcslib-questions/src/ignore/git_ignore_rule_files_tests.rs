// codechi:test zut
use super::{assert_read::assert_read, git_ignore_rule_files};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitFilesAsked::*, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath::*};
use std::path::Path;

#[test]
fn ordered_paths() {
    let dir = Path::new("repo");
    let main = vec![("repo/.git".into(), Folder(vec![]))];
    let linked = vec![("repo/.git".into(), File(b"gitdir: admin\n".to_vec()))];
    let configured = Ok(GitReply::Ok(b"~/global\n".to_vec()));
    let unset = Ok(GitReply::Exit { status: Some(1), args: vec![], signal: None, stderr: String::new() });
    let kind = Kind("repo/.git".into(), true);
    let normal = vec![kind.clone(), Home];
    for (tree, reply, expected, asked) in [
        (main.clone(), configured.clone(), Ok(vec!["repo/.git/info/exclude".into(), "home/global".into()]), normal.clone()),
        (linked, configured.clone(), Ok(vec!["repo/admin/info/exclude".into(), "home/global".into()]),
            vec![kind.clone(), ReadBytes("repo/.git".into()), Home]),
        (vec![], configured, Ok(vec!["home/global".into()]), normal.clone()),
        (vec![], unset.clone(), Ok(vec![]), normal.clone()),
        (main.clone(), unset, Ok(vec!["repo/.git/info/exclude".into()]), normal.clone()),
        (main.clone(), Ok(GitReply::Unavailable), Ok(vec!["repo/.git/info/exclude".into()]), normal.clone()),
        (vec![], Ok(GitReply::Unavailable), Err(VcsError::Unavailable), normal),
        (main, Err(VcsError::Unavailable), Err(VcsError::Unavailable), vec![kind]),
    ] {
        let files = ScriptedGitFiles::new(tree, Some("home".into()));
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        assert_eq!(git_ignore_rule_files(&run, &files, GitEnvPolicy::Hook, dir), expected);
        assert_eq!(files.asked(), asked);
        assert_read(&run, dir, &["config", "--get", "core.excludesFile"]);
    }
}
