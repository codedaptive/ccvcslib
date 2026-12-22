// codechi:test zut
use super::git_index_as_tree_tests::check_calls;
use crate::git_tree_with_paths;
use ccvcslib_data::{GitEnvPolicy, Revision, TreeWithPathsOutcome::*, TreeWithPathsRefusal::*, VcsError, VcsFailure};
use ccvcslib_run_api::{GitLimit::*, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;

#[test]
fn git_tree_with_paths_requests_and_answers() {
    let dir = Path::new("repo");
    let root = Path::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let files = || ScriptedGitFiles::new(vec![(root.into(), ScriptedPath::Folder(vec![]))], None).with_temp_dir(root.into());
    let base = Revision("1".repeat(40));
    let from = Revision("2".repeat(40));
    let short = Revision("abc".into());
    let bad = Err(VcsError::Failed("not a revision id".into()));
    let mut invalid = vec![
        (&short, &from, vec![], bad.clone()), (&base, &short, vec![], bad.clone()),
        (&short, &from, vec!["-x".into()], bad),
        (&base, &from, vec!["a".into(), "a/b".into()], Ok(Refused(Overlap { folder: "a".into(), inner: "a/b".into() }))),
    ];
    for path in ["", "a\0b"] {
        invalid.push((&base, &from, vec![path.into()], Ok(Refused(Unusable { path: path.into() }))));
    }
    for path in ["/a", "a/", "a//b", "a/./b", "a/../b"] {
        invalid.push((&base, &from, vec![path.into()], Ok(Refused(NotAsStored { path: path.into() }))));
    }
    for (base, from, names, answer) in invalid {
        let run = ScriptedGitRun::new(vec![]);
        let files = files();
        assert_eq!(git_tree_with_paths(&run, &files, GitEnvPolicy::Hook, dir, base, from, &names), answer);
        assert!(run.asked().is_empty() && files.asked().is_empty());
    }
    let names = ["-x", "a/-y", "a*", "a:b"].map(String::from);
    let ok = |s: &str| GitReply::Ok(s.as_bytes().to_vec());
    let id = "3".repeat(40);
    let listing = ok(&format!("100644 blob {id}\t-x\x00100755 blob {id}\ta*\x00120000 blob {id}\ta:b\0"));
    let complete = ok(&format!("100644 blob {id}\t-x\0"));
    let single = ["-x".to_string()];
    let single_input = format!("100644 {id}\t-x\0");
    let folders = ok(&format!("040000 tree {id}\ta/-y\x00040000 tree {id}\t-x\0"));
    let folder = ok(&format!("040000 tree {id}\ta/-y\0"));
    let input = format!("100644 {id}\t-x\x000 {}\ta/-y\x00100755 {id}\ta*\x00120000 {id}\ta:b\0", "0".repeat(40));
    let refusal = GitReply::Exit { status: Some(128), signal: None, args: vec![], stderr: "file blocks folder\n".into() };
    let tree = || ok(&format!("{}\n", "4".repeat(40)));
    let success = Ok(Tree(Revision("4".repeat(40))));
    let cfg = "diff.autoRefreshIndex=false";
    let read = vec!["-c", cfg, "ls-tree", "-z", "--full-tree", "--end-of-options"];
    let base_id = "1".repeat(40);
    let from_id = "2".repeat(40);
    let calls = [
        ("repo", [read.as_slice(), &[&from_id, "--", "-x", "a/-y", "a*", "a:b"]].concat(), "literal", None, Bounded),
        ("repo", [read.as_slice(), &[&base_id, "--", "a/-y"]].concat(), "literal", None, Bounded),
        ("repo", vec!["read-tree", "--end-of-options", &base_id], "temp", None, BoundedWrite),
        ("repo", vec!["update-index", "-z", "--index-info"], "temp", Some(input.as_bytes()), BoundedWrite),
        ("repo", vec!["write-tree"], "temp", None, BoundedWrite),
        ("repo", vec!["update-index", "-z", "--index-info"], "temp", Some(&b""[..]), BoundedWrite),
        ("repo", [read.as_slice(), &[&from_id, "--", "-x"]].concat(), "literal", None, Bounded),
        ("repo", vec!["update-index", "-z", "--index-info"], "temp", Some(single_input.as_bytes()), BoundedWrite),
    ];
    for (paths, steps, replies, answer) in [
        (&names[..], vec![0], vec![folders], Ok(Refused(FolderInFrom { path: "-x".into() }))),
        (&names, vec![0,1], vec![listing.clone(), folder], Ok(Refused(FolderInBase { path: "a/-y".into() }))),
        (&names, vec![0,1,2,3,4], vec![listing.clone(), ok(""), ok(""), ok(""), tree()], success.clone()),
        (&single, vec![6,2,7], vec![complete, ok(""), refusal],
            Err(VcsError::Failed(VcsFailure::new("file blocks folder", Some(128))))),
        (&[], vec![2,5,4], vec![ok(""), ok(""), tree()], success),
        (&[], vec![2], vec![GitReply::Unavailable], Err(VcsError::Unavailable)),
        (&[], vec![2], vec![GitReply::Failed("start".into())], Err(VcsError::Failed("start".into()))),
        (&[], vec![2,5,4], vec![ok(""), ok(""), ok("bad")], Err(VcsError::Failed("write-tree answered no tree id: \"bad\"".into()))),
    ] {
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        let files = files();
        assert_eq!(git_tree_with_paths(&run, &files, GitEnvPolicy::Hook, dir, &base, &from, paths), answer);
        check_calls(&run, &files, &steps.into_iter().map(|i: usize| calls[i].clone()).collect::<Vec<_>>(), false);
    }
}
