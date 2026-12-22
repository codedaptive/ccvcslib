// codechi:test zut
use super::git_index_as_tree_tests::check_calls;
use crate::git_tree_of_entries;
use ccvcslib_data::{GitEnvPolicy, Revision, RevisionEntryKind::*, TreeEntryAt, VcsError, VcsFailure};
use ccvcslib_run_api::{GitLimit::BoundedWrite, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn git_tree_of_entries_requests_and_answers() {
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let files = || ScriptedGitFiles::new(vec![(root.into(), ScriptedPath::Folder(vec![]))], None).with_temp_dir(root.into());
    let dir = Path::new("repo");
    let entry = |path: &str| TreeEntryAt { path: path.into(), id: Revision("1".repeat(40)), kind: File };
    let mut invalid = vec![
        (vec![TreeEntryAt { kind: Folder, ..entry("a") }], "not a usable entry: \"a\": a Folder kind".to_string()),
        (vec![entry("a"), entry("a")], "not a usable entry: \"a\": given twice".into()),
        (vec![entry("a"), entry("a/b")], "not a usable entry: \"a/b\": inside \"a\"".into()),
        (vec![entry("a/b"), entry("a")], "not a usable entry: \"a/b\": inside \"a\"".into()),
        (vec![TreeEntryAt { id: Revision("abc".into()), ..entry("a") }], "not a revision id".into()),
        (vec![TreeEntryAt { id: Revision("g".repeat(40)), ..entry("a") }], "not a revision id".into()),
    ];
    for path in ["", "a\0b"] {
        invalid.push((vec![entry(path)], format!("not a usable entry: {path:?}: empty or holds a NUL")));
    }
    for path in ["/a", "a/", "a//b", "./a", "a/./b", "a/../b"] {
        invalid.push((vec![entry(path)], format!("not a usable entry: {path:?}: not as a tree stores it")));
    }
    for (entries, message) in invalid {
        let run = ScriptedGitRun::new(vec![]);
        let files = files();
        assert_eq!(git_tree_of_entries(&run, &files, GitEnvPolicy::Hook, dir, &entries), Err(VcsError::Failed(message.into())));
        assert!(run.asked().is_empty() && files.asked().is_empty());
    }
    let entries = [
        entry("evidence.json"), TreeEntryAt { kind: ExecutableFile, ..entry("attachments/run") },
        TreeEntryAt { kind: Link, ..entry("-x") },
        TreeEntryAt { kind: NestedRepository, id: Revision("2".repeat(40)), ..entry("module") },
    ];
    let id = "1".repeat(40);
    let input = format!("100644 {id}\tevidence.json\x00100755 {id}\tattachments/run\x00120000 {id}\t-x\x00160000 {}\tmodule\0", "2".repeat(40));
    let calls = [
        ("repo", vec!["update-index", "-z", "--index-info"], "temp", Some(input.as_bytes()), BoundedWrite),
        ("repo", vec!["write-tree"], "temp", None, BoundedWrite),
    ];
    let missing = GitReply::Exit { status: Some(128), signal: None, args: vec![], stderr: "missing blob\n".into() };
    let empty = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    for (given, reply, expected) in [
        (&entries[..], GitReply::Ok(format!("{}\n", "3".repeat(40)).into_bytes()), Ok(Revision("3".repeat(40)))),
        (&[], GitReply::Ok(empty.as_bytes().to_vec()), Ok(Revision(empty.into()))),
        (&entries, missing, Err(VcsError::Failed(VcsFailure::new("missing blob", Some(128))))),
        (&entries, GitReply::Unavailable, Err(VcsError::Unavailable)),
        (&entries, GitReply::Failed("start".into()), Err(VcsError::Failed("start".into()))),
    ] {
        let mut script = vec![];
        if !given.is_empty() { script.push(GitScripted::Reply(Ok(GitReply::Ok(vec![])))); }
        script.push(GitScripted::Reply(Ok(reply)));
        let run = ScriptedGitRun::new(script);
        let files = files();
        assert_eq!(git_tree_of_entries(&run, &files, GitEnvPolicy::Hook, dir, given), expected);
        check_calls(&run, &files, &calls[usize::from(given.is_empty())..], false);
    }
}
