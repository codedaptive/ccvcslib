// codechi:test zut
use super::commit_with_hooks_run;
use ccvcslib_data::{CommitHook, GitEnvPolicy::Lifecycle, HooksRun, Revision};
use ccvcslib_run_api::{scripted_output, GitAsked, GitFilesAsked as Asked, GitReply, GitScripted};
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn hooks_use_private_index_and_message_folders() {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let index = root.join("ccvcslib-run-0");
    let folder = root.join("ccvcslib-run-1");
    let path = folder.join("message");
    let tree = Revision("1111111111111111111111111111111111111111".into());
    let reply = |bytes: &[u8]| GitScripted::Reply(Ok(GitReply::Ok(bytes.to_vec())));
    for exit in [0, 17] {
        let files = ScriptedGitFiles::new(vec![(root.into(), ScriptedPath::Folder(vec![]))], None)
            .with_temp_dir(root.into());
        let mut script = vec![
            reply(b"false\n"), reply(b"tree\n"), reply(b""), reply(b"false\n"),
            GitScripted::Output(Ok(scripted_output(0, b"", b""))),
            GitScripted::Output(Ok(scripted_output(exit, b"", b""))),
        ];
        let mut calls = vec![
            Asked::TempDir,
            Asked::FreshName(root.into(), "ccvcslib-run".into()),
            Asked::CreateDir(index.clone()),
            Asked::TempDir,
            Asked::FreshName(root.into(), "ccvcslib-run".into()),
            Asked::CreateDir(folder.clone()),
            Asked::Write(path.clone(), b"subject\n".to_vec()),
        ];
        if exit == 0 {
            script.push(reply(b"2222222222222222222222222222222222222222\n"));
            calls.push(Asked::ReadBytes(path.clone()));
        }
        calls.extend([Asked::RemoveDirAll(folder.clone()), Asked::RemoveDirAll(index.clone())]);
        let run = ScriptedGitRun::new(script);
        match commit_with_hooks_run(&run, &files, Lifecycle, Path::new("repo"), &tree, "subject\n").unwrap() {
            HooksRun::Hooked { tree, message } => {
                assert_eq!(exit, 0);
                assert_eq!(tree.0, "2222222222222222222222222222222222222222");
                assert_eq!(message, "subject\n");
            }
            HooksRun::Refused { hook, exit: code, .. } => {
                assert_eq!((exit, hook, code), (17, CommitHook::CommitMsg, 17));
            }
        }
        assert_eq!(files.asked(), calls);
        let asked = run.asked();
        let [GitAsked::Hook(pre), GitAsked::Hook(msg)] = &asked[4..6] else { panic!("{asked:?}") };
        assert_eq!(pre.env[0], ("GIT_INDEX_FILE".into(), Some(index.join("index").to_str().unwrap().into())));
        assert_eq!(msg.env, pre.env);
        assert_eq!(msg.args, ["hook", "run", "--ignore-missing", "commit-msg", "--", path.to_str().unwrap()]);
    }
}
