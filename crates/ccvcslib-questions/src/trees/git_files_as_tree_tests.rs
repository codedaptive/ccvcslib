// codechi:test zut
use super::git_index_as_tree_tests::check_calls;
use crate::git_files_as_tree;
use ccvcslib_data::{Exclude::*, GitEnvPolicy, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{GitLimit::*, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path as Dir;

#[test]
fn git_files_as_tree_requests_and_answers() {
    let root = Dir::new(if cfg!(windows) { "C:/tmp" } else { "/tmp" });
    let files = || ScriptedGitFiles::new(vec![(root.into(), ScriptedPath::Folder(vec![]))], None).with_temp_dir(root.into());
    let dir = Dir::new("repo");
    let base = Revision("1".repeat(40));
    let short = Revision("abc1234".into());
    let mut invalid = vec![(&short, vec![], "not a revision id".to_string())];
    let mut bad = vec!["", "..", "a/./b", "a//b", "/a", "a/", "a\0b"];
    if cfg!(windows) { bad.push("w\\z"); }
    for path in bad {
        for exclude in [Folder(path.into()), Path(path.into())] {
            invalid.push((&base, vec![exclude], format!("not a usable exclude: {path:?}")));
        }
    }
    for (id, excludes, reason) in invalid {
        let files = files();
        let run = ScriptedGitRun::new(vec![]);
        assert_eq!(git_files_as_tree(&run, &files, GitEnvPolicy::Hook, dir, id, &excludes), Err(VcsError::Failed(reason.into())));
        assert!(run.asked().is_empty() && files.asked().is_empty());
    }
    let mut excludes = vec![Folder("-out".into()), Path("-big.bin".into()), Folder("!b/*?[]".into()),
        Path("!]*?[".into()), Path("!/x".into()), Path("!/^".into())];
    let mut add = vec!["add", "--sparse", "-A", "--", ".", ":(exclude,glob)**/-out/**", ":(exclude,glob)[-]big.bin",
        ":(exclude,glob)**/!b/[*][?][[]]/**", ":(exclude,glob)![]][*][?][[]", ":(exclude,glob)!/[x]", ":(exclude,glob)!/^"];
    if !cfg!(windows) {
        excludes.extend([Folder("w\\z".into()), Path("w\\z".into())]);
        add.extend([r":(exclude,glob)**/w[\\]z/**", r":(exclude,glob)[w][\\]z"]);
    }
    let ok = |s: &str| GitReply::Ok(s.as_bytes().to_vec());
    let tree = || ok(&format!("{}\n", "2".repeat(40)));
    let success = Ok(Revision("2".repeat(40)));
    let broken = GitReply::Exit { status: Some(128), stderr: "no patterns\n".into(), args: vec![], signal: None };
    let failed = GitReply::Exit { status: Some(128), stderr: "index write failed\n".into(), args: vec![], signal: None };
    let records = "100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 0\tin\x00\
                   100755 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb 0\tout\0";
    let cfg = "diff.autoRefreshIndex=false";
    let env = "temp literal";
    let id = "1".repeat(40);
    let calls = [
        ("repo", vec!["-c", cfg, "rev-parse", "--show-prefix"], "stored", None, Bounded),
        ("repo", vec!["read-tree", "--end-of-options", &id], env, None, BoundedWrite),
        ("repo", vec!["-c", cfg, "config", "--type=bool", "--get", "core.sparseCheckout"], env, None, Bounded),
        ("repo", vec!["-c", cfg, "ls-files", "-z"], env, None, Bounded),
        ("repo", vec!["-c", cfg, "sparse-checkout", "check-rules", "-z"], env, Some(&b"in\0out\0"[..]), Bounded),
        ("repo", vec!["-c", cfg, "update-index", "-z", "--skip-worktree", "--stdin"], env, Some(b"out\0"), BoundedWrite),
        ("repo", vec!["-c", cfg, "ls-files", "-s", "-z"], env, None, Bounded),
        ("repo", add, "temp", None, Unlimited),
        ("repo", vec!["update-index", "-z", "--index-info"], env,
            Some(b"100755 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb 0\tout\0"), BoundedWrite),
        ("repo", vec!["write-tree"], env, None, BoundedWrite),
    ];
    for (steps, replies, expected) in [
        (vec![0], vec![ok("sub/\n")], Err(VcsError::Failed("not the top of a working copy".into()))),
        (vec![0,1], vec![ok(""), GitReply::Unavailable], Err(VcsError::Unavailable)),
        (vec![0,1,2,7,9], vec![ok(""), ok(""), ok("false"), ok(""), tree()], success.clone()),
        (vec![0,1,2,3,4], vec![ok("\n"), ok(""), ok("true"), ok("in\0out\0"), broken],
            Err(VcsError::Failed(VcsFailure::new("no patterns", Some(128))))),
        (vec![0,1,2,3,4,5,6,7,8,9], vec![ok("\n"), ok(""), ok("true"), ok("in\0out\0"), ok("in\0"),
            ok(""), ok(records), ok(""), ok(""), tree()], success.clone()),
        (vec![0,1,2,3,4,7,9], vec![ok("\n"), ok(""), ok("true"), ok("in\0out\0"), ok("in\0out\0"), ok(""), tree()], success),
        (vec![0,1,2,3,4,5,6,7,8], vec![ok("\n"), ok(""), ok("true"), ok("in\0out\0"), ok("in\0"),
            ok(""), ok(records), ok(""), failed], Err(VcsError::Failed(VcsFailure::new("index write failed", Some(128))))),
    ] {
        let files = files();
        let run = ScriptedGitRun::new(replies.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        assert_eq!(git_files_as_tree(&run, &files, GitEnvPolicy::Hook, dir, &base, &excludes), expected);
        check_calls(&run, &files, &steps.into_iter().map(|i: usize| calls[i].clone()).collect::<Vec<_>>(), false);
    }
}
