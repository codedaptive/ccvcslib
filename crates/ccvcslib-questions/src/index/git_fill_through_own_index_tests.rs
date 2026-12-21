// codechi:test zut
use crate::git_fill_through_own_index;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, VcsError};
use ccvcslib_run_api::{GitAsked, GitFiles, GitFilesAsked::*, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn fill_uses_a_private_index_and_cleans_up_on_failure() {
    let root = Path::new(if cfg!(windows) { "C:/work" } else { "/work" });
    let dir = Path::new("copy");
    let index = dir.join(".git/index");
    let folder = root.join(dir).join(".git");
    let private = folder.join("ccvcslib-fill-0.index");
    let lock = folder.join("index.lock");
    let lock_text = format!("{}.lock", root.join(&index).display());
    let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
    for (row, checkout, expected) in [
        ("refused", GitReply::Unavailable, VcsError::Unavailable),
        ("held", GitReply::Ok(vec![]), VcsError::Failed(
            format!("{lock_text} exists: another git holds the index lock").into(),
        )),
        ("rename", GitReply::Ok(vec![]), VcsError::Failed(
            format!("installing {}: {missing}", root.join(&index).display()).into(),
        )),
    ] {
        let mut tree = vec![(folder.clone(), ScriptedPath::Folder(vec![]))];
        if row == "held" {
            tree.push((lock.clone(), ScriptedPath::File(vec![])));
        }
        let files = ScriptedGitFiles::new(tree, None).with_cwd(root.into()).with_temp_dir(root.into());
        let run = ScriptedGitRun::new(vec![
            GitScripted::Reply(Ok(GitReply::Ok(vec![]))), GitScripted::Reply(Ok(checkout)),
        ]);
        assert_eq!(git_fill_through_own_index(&run, &files, Lifecycle, dir, &index), Err(expected), "{row}");
        let asked = run.asked();
        let [GitAsked::Reply(read), GitAsked::Reply(write)] = asked.as_slice() else { panic!("{row}: {asked:?}") };
        assert_eq!(read.args, ["read-tree", "--reset", "--no-sparse-checkout", "HEAD"], "{row}");
        assert_eq!(write.args, ["checkout-index", "-a", "-f", "-u", "--ignore-skip-worktree-bits"], "{row}");
        for r in [read, write] {
            assert_eq!((&*r.cwd, r.policy, r.limit), (dir, Lifecycle, GitLimit::Unlimited), "{row}");
            assert!(r.stdin.is_none() && r.control.is_none(), "{row}");
            assert_eq!(r.env, [
                ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
                ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
                ("GIT_ADVICE".into(), Some("0".into())),
                ("GIT_INDEX_FILE".into(), Some(private.to_str().unwrap().into())),
                ("GIT_CONFIG_COUNT".into(), Some("1".into())),
                ("GIT_CONFIG_KEY_0".into(), Some("core.splitIndex".into())),
                ("GIT_CONFIG_VALUE_0".into(), Some("false".into())),
            ], "{row}");
        }
        let mut calls = vec![
            Absolute(index.clone()), FreshName(folder.clone(), "ccvcslib-fill".into()), Kind(private.clone(), false),
        ];
        if row != "refused" {
            calls.push(CreateNew(lock.clone()));
        }
        if row == "rename" {
            calls.extend([Rename(private.clone(), lock.clone()), RemoveFile(lock.clone())]);
        }
        calls.extend([RemoveFile(private.clone()), RemoveFile(folder.join("ccvcslib-fill-0.index.lock"))]);
        assert_eq!(files.asked(), calls, "{row}");
        assert_eq!(files.exists(&lock), row == "held", "{row}");
        assert!(!files.exists(&root.join(&index)), "{row}");
    }
}
