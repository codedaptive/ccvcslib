// codechi:test zut
use super::{assert_read::assert_read, git_ignore_rule_files_by_role};
use ccvcslib_data::{GitEnvPolicy, IgnoreRole::*, IgnoreRuleFile, VcsError};
use ccvcslib_run_api::{GitFilesAsked::*, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn ordered_roles() {
    let dir = Path::new("repo");
    let main = vec![("repo/.git".into(), Folder(vec![]))];
    let linked = |common| vec![
        ("repo/.git".into(), File(b"gitdir: admin/wt\n".to_vec())),
        ("repo/admin/wt/commondir".into(), common),
    ];
    let own = IgnoreRuleFile { path: "repo/admin/wt/info/exclude".into(), role: WorkingCopyExclude };
    let repo = IgnoreRuleFile { path: "repo/.git/info/exclude".into(), role: RepositoryExclude };
    let global = IgnoreRuleFile { path: "home/global".into(), role: ExcludesFile };
    let configured = Ok(GitReply::Ok(b"~/global\n".to_vec()));
    let kind = Kind("repo/.git".into(), true);
    let normal = vec![kind.clone(), ReadBytes("repo/.git/commondir".into()), Home];
    let worktree = vec![kind.clone(), ReadBytes("repo/.git".into()), ReadBytes("repo/admin/wt/commondir".into()), Home];
    for (tree, reply, expected, asked) in [
        (main.clone(), configured.clone(), Ok(vec![repo.clone(), global.clone()]), normal.clone()),
        (linked(File(b"../.././.git  \nother".to_vec())), configured.clone(),
            Ok(vec![own.clone(), repo.clone(), global.clone()]), worktree.clone()),
        (linked(Refused(ErrorKind::PermissionDenied)), configured.clone(), Ok(vec![own, global.clone()]), worktree),
        (vec![], configured, Ok(vec![global]), vec![kind.clone(), Home]),
        (main.clone(), Ok(GitReply::Unavailable), Ok(vec![repo]), normal.clone()),
        (vec![], Ok(GitReply::Unavailable), Err(VcsError::Unavailable), vec![kind, Home]),
        (main, Err(VcsError::Unavailable), Err(VcsError::Unavailable), normal[..2].to_vec()),
    ] {
        let files = ScriptedGitFiles::new(tree, Some("home".into()));
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(reply)]);
        assert_eq!(git_ignore_rule_files_by_role(&run, &files, GitEnvPolicy::Hook, dir), expected);
        assert_eq!(files.asked(), asked);
        assert_read(&run, dir, &["config", "--get", "core.excludesFile"]);
    }
}
