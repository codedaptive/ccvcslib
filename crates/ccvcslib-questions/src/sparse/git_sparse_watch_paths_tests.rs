// codechi:test zut
use crate::git_sparse_watch_paths;
use ccvcslib_data::VcsError::Failed;
use ccvcslib_run_api::{GitFilesAsked::{Kind, ReadBytes}, ScriptedGitFiles, ScriptedPath::{File, Folder, Link}};
use std::path::{Path, PathBuf};

#[test]
fn watches_sparse_set() {
    let dot = "w/.git";
    let info = "w/.git/info";
    let patterns = "w/.git/info/sparse-checkout";
    let index = "w/.git/index";
    let config = "w/.git/config";
    let work = "w/.git/config.worktree";
    let admin = "w/admin";
    let common = "w/admin/commondir";
    let own_patterns = "w/admin/info/sparse-checkout";
    let own_index = "w/admin/index";
    let own_work = "w/admin/config.worktree";
    let folder = || Folder(vec![]);
    let file = || File(vec![]);
    let pointer = || File(b"gitdir: admin".to_vec());
    let kind = |p: &str| Kind(p.into(), false);
    let start = [kind(dot), Kind(dot.into(), true), ReadBytes(dot.into()), ReadBytes(common.into())];
    let full = [patterns, index, config, work];
    let fallback = [patterns, info, index, config, work];
    let unknown = if cfg!(windows) { "not a git folder or link: w\\.git" } else { "not a git folder or link: w/.git" };
    for (label, tree, prefix, checks, expected) in [
        ("full", vec![(dot, folder()), (patterns, file()), (index, file()), (config, file()), (work, file())],
            &start[..2], &full[..], Ok(vec![patterns, index, config, work])),
        ("no index", vec![(dot, folder()), (patterns, Link("gone".into())), (config, file())],
            &start[..2], &full[..], Ok(vec![patterns, dot, config])),
        ("no info", vec![(dot, folder()), (index, file())],
            &start[..2], &fallback[..], Ok(vec![dot, index])),
        ("neither", vec![(dot, folder())], &start[..2], &fallback[..], Ok(vec![dot])),
        ("no patterns", vec![(dot, folder()), (info, folder()), (index, file()), (config, file())],
            &start[..2], &fallback[..], Ok(vec![info, index, config])),
        ("separate", vec![(dot, pointer()), ("w/admin/config", file())],
            &start[..], &[own_patterns, "w/admin/info", own_index, "w/admin/config", own_work][..],
            Ok(vec![admin, "w/admin/config"])),
        ("linked", vec![(dot, pointer()), (common, File(b"../main".to_vec())), (own_patterns, file()),
            (own_index, file()), ("w/main/config", file()), (own_work, file())],
            &start[..], &[own_patterns, own_index, "w/main/config", own_work][..],
            Ok(vec![own_patterns, own_index, "w/main/config", own_work])),
        ("absent", vec![], &start[..1], &[], Err(Failed("no .git of its own".into()))),
        ("dangling", vec![(dot, Link("gone".into()))], &start[..2], &[], Err(Failed(unknown.into()))),
        ("other text", vec![(dot, File(b"other".to_vec()))], &start[..3], &[], Err(Failed(unknown.into()))),
    ] {
        let files = ScriptedGitFiles::new(tree.into_iter().map(|(p, entry)| (p.into(), entry)).collect(), None);
        assert_eq!(git_sparse_watch_paths(&files, Path::new("w")),
            expected.map(|paths| paths.into_iter().map(PathBuf::from).collect()), "{label}");
        let mut asked = prefix.to_vec();
        asked.extend(checks.iter().map(|path| kind(path)));
        assert_eq!(files.asked(), asked, "{label}");
    }
}
