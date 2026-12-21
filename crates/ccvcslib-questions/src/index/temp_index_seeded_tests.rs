// codechi:test zut
use crate::TempIndex;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitFiles, GitFilesAsked as Asked, GitLimit, GitReply, GitScripted};
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn seeded_copies_the_index_named_by_git() {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let folder = root.join("ccvcslib-run-0");
    let path = folder.join("index");
    let found = GitReply::Ok(b"/store/custom index\n".to_vec());
    let refused = GitReply::Exit { status: Some(128), stderr: "fatal: refused\n".into(), args: vec![], signal: None };
    let copy_error = format!("cannot copy the index /store/custom index to {}: permission denied", path.display());
    for (reply, source, expected) in [
        (found.clone(), Some(ScriptedPath::File(vec![1, 0, 255])), Ok(Ok(vec![1, 0, 255]))),
        (found.clone(), None, Ok(Err(ErrorKind::NotFound))),
        (found, Some(ScriptedPath::Refused(ErrorKind::PermissionDenied)), Err(VcsError::Failed(copy_error.into()))),
        (refused, None, Err(VcsError::Failed(VcsFailure::new("fatal: refused", Some(128))))),
    ] {
        let mut paths = vec![(root.into(), ScriptedPath::Folder(vec![]))];
        if let Some(entry) = source {
            paths.push(("/store/custom index".into(), entry));
        }
        let files = ScriptedGitFiles::new(paths, None).with_temp_dir(root.into());
        let mut calls = vec![];
        if matches!(reply, GitReply::Ok(_)) {
            calls.extend([
                Asked::TempDir,
                Asked::FreshName(root.into(), "ccvcslib-run".into()),
                Asked::CreateDir(folder.clone()),
                Asked::Copy("/store/custom index".into(), path.clone()),
            ]);
            if expected.is_ok() {
                calls.push(Asked::ReadBytes(path.clone()));
            }
            calls.push(Asked::RemoveDirAll(folder.clone()));
        }
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        let result = TempIndex::seeded(&run, &files, GitEnvPolicy::Lifecycle, Path::new("repo"), &[("EXTRA", Some("x"))]);
        assert_eq!(result.map(|temp| files.read_bytes(temp.path()).map_err(|e| e.kind())), expected);
        assert_eq!(files.asked(), calls);
        let asked = run.asked();
        let [GitAsked::Reply(request)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(request.cwd, Path::new("repo"));
        assert_eq!(request.policy, GitEnvPolicy::Lifecycle);
        assert_eq!(request.limit, GitLimit::Bounded);
        assert!(request.stdin.is_none());
        assert!(request.control.is_none());
        assert_eq!(request.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--path-format=absolute", "--git-path", "index"]);
        assert_eq!(request.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("EXTRA".into(), Some("x".into())),
        ]);
    }
}
