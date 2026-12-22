// codechi:test zut
use super::git_changes;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{ChangeKind, ChangedPath, Changes, ChangesSince, GitEnvPolicy::Hook, Revision, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked as Asked, GitLimit, GitReply, ScriptedGitFiles, ScriptedPath};
use std::path::Path;

#[test]
fn changes_resolves_parent_before_status_and_optional_patch() {
    let files = ScriptedGitFiles::new(vec![], None);
    for name in ["HEAD", "--all"] {
        let run = script(vec![]);
        assert_eq!(git_changes(&run, &files, Hook, Path::new("repo"), &ChangesSince::Revision(Revision(name.into()))),
            Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    let parent = &["-c", "diff.autoRefreshIndex=false", "-c", "core.quotePath=false", "rev-parse", "--verify",
        "--quiet", "HEAD~1^{commit}"][..];
    let status = &["-c", "core.quotePath=false", "diff", "--name-status", "--find-renames", "--relative", "-z",
        "HEAD~1...HEAD", "--"][..];
    let patch = &["-c", "core.quotePath=false", "diff", "--unified=0", "--inter-hunk-context=0", "--no-color",
        "--no-ext-diff", "--no-textconv", "--find-renames", "--relative", "--src-prefix=a/", "--dst-prefix=b/",
        "HEAD~1...HEAD", "--"][..];
    let absent = GitReply::Exit { status: Some(1), stderr: String::new(), args: vec![], signal: None };
    let found = || GitReply::Ok(b"abcd\n".to_vec());
    let added = || GitReply::Ok(b"A\0x\0".to_vec());
    let paths = || vec![ChangedPath { path: "x".into(), kind: ChangeKind::Added }];
    for (replies, args, expected) in [
        (vec![absent], vec![parent], Ok(None)),
        (vec![outside()], vec![parent], Err(VcsError::NotAWorkingCopy)),
        (vec![found(), outside()], vec![parent, status], Err(VcsError::NotAWorkingCopy)),
        (vec![found(), GitReply::Ok(vec![])], vec![parent, status],
            Ok(Some(Changes { paths: vec![], patch: Some(String::new()) }))),
        (vec![found(), added(), outside()], vec![parent, status, patch],
            Ok(Some(Changes { paths: paths(), patch: None }))),
        (vec![found(), added(), GitReply::Ok(b"+++ b/x\n".to_vec())], vec![parent, status, patch],
            Ok(Some(Changes { paths: paths(), patch: Some("+++ b/x\n".into()) }))),
    ] {
        let run = script(replies);
        assert_eq!(git_changes(&run, &files, Hook, Path::new("repo"), &ChangesSince::LastRevision), expected);
        check(&run, &args, GitLimit::Bounded);
    }
    assert!(files.asked().is_empty());
}

#[test]
fn changes_uses_one_private_index_for_both_passes() {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let folder = root.join("ccvcslib-run-0");
    let index = folder.join("index");
    let id = "1111111111111111111111111111111111111111";
    let since = ChangesSince::Revision(Revision(id.into()));
    for (seed, status, patch, path, kind) in [
        (Some(vec![1, 2]), "A\0x\0", "+++ b/x\n", "x", ChangeKind::Added),
        (None, "D\0README.md\0", "--- a/README.md\n+++ /dev/null\n", "README.md", ChangeKind::Deleted),
        (Some(b"DIRC\0\0\0\x03...sdir...".to_vec()), "M\0src/deep/sub/leaf.ts\0",
            "+++ b/src/deep/sub/leaf.ts\n", "src/deep/sub/leaf.ts", ChangeKind::Changed),
    ] {
        let mut entries = vec![(root.into(), ScriptedPath::Folder(vec![]))];
        if let Some(bytes) = seed {
            entries.push(("/store/custom index".into(), ScriptedPath::File(bytes)));
        }
        let files = ScriptedGitFiles::new(entries, None).with_temp_dir(root.into());
        let run = script(vec![
            GitReply::Ok(b"/store/custom index\n".to_vec()),
            GitReply::Ok(status.as_bytes().to_vec()),
            GitReply::Ok(patch.as_bytes().to_vec()),
        ]);
        assert_eq!(git_changes(&run, &files, Hook, Path::new("repo"), &since), Ok(Some(Changes {
            paths: vec![ChangedPath { path: path.into(), kind }],
            patch: Some(patch.into()),
        })), "{path}");
        assert_eq!(files.asked(), [
            Asked::TempDir,
            Asked::FreshName(root.into(), "ccvcslib-run".into()),
            Asked::CreateDir(folder.clone()),
            Asked::Copy("/store/custom index".into(), index.clone()),
            Asked::RemoveDirAll(folder.clone()),
        ], "{path}");
        let asked = run.asked();
        let [GitAsked::Reply(read), GitAsked::Reply(status), GitAsked::Reply(patch)] = asked.as_slice()
        else { panic!("{path}: {asked:?}") };
        assert_eq!(read.args, ["-c", "diff.autoRefreshIndex=false", "rev-parse", "--path-format=absolute", "--git-path", "index"]);
        assert_eq!(read.env.last(), Some(&("GIT_NO_LAZY_FETCH".into(), Some("1".into()))));
        for (diff, mode) in [(status, "--name-status"), (patch, "--unified=0")] {
            assert_eq!(diff.args[2..4], ["diff", mode]);
            assert_eq!(diff.args[diff.args.len() - 2..], [id, "--"]);
            assert_eq!(diff.env[0], ("GIT_INDEX_FILE".into(), Some(index.to_str().unwrap().into())), "{path}");
            assert_eq!(diff.env[4..], read.env);
        }
    }
}
