// codechi:test zut
use super::git_sparse_patterns;
use ccvcslib_data::{GitEnvPolicy::Hook, SparsePatterns, VcsError::Failed, VcsFailure};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn sparse_patterns_requests_and_answers() {
    let dir = Path::new("w");
    let linked = vec![
        (dir.join(".git"), File(b"gitdir: admin\n".to_vec())),
        (dir.join("admin/info/sparse-checkout"), File(b"# header\n*.md  \n!/x/".to_vec())),
    ];
    let answer = |cone| Ok(SparsePatterns { patterns: vec!["*.md".into(), "!/x/".into()], cone });
    for (tree, reply, expected) in [
        (linked.clone(), GitReply::Ok(b"true\0".to_vec()), answer(true)),
        (linked.clone(), GitReply::Ok(b"false\0".to_vec()), answer(false)),
        (linked.clone(), GitReply::Exit { status: Some(1), stderr: String::new(), args: vec![], signal: None }, answer(false)),
        (linked.clone(), GitReply::Ok(b"true".to_vec()), Err(Failed("not a boolean: \"true\"".into()))),
        (linked, GitReply::Exit { status: Some(128), stderr: "bad boolean\n".into(), args: vec![], signal: None },
            Err(Failed(VcsFailure::new("bad boolean", Some(128))))),
        (vec![(dir.join(".git"), Folder(vec![]))], GitReply::Ok(b"true\0".to_vec()),
            Ok(SparsePatterns { patterns: vec![], cone: true })),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_sparse_patterns(&run, &ScriptedGitFiles::new(tree, None), Hook, dir), expected);
        let asked = run.asked();
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{asked:?}") };
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "config", "-z", "--type=bool",
            "--get", "core.sparseCheckoutCone"]);
        assert_eq!(req.cwd, dir);
        assert_eq!(req.policy, Hook);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert_eq!(req.stdin, None);
    }
    let file = dir.join(".git").join("info").join("sparse-checkout");
    for data in [None, Some(Refused(ErrorKind::PermissionDenied)), Some(File(vec![0xff]))] {
        let run = ScriptedGitRun::new(vec![]);
        let tree = match &data {
            None => vec![],
            Some(entry) => vec![(dir.join(".git"), Folder(vec![])), (file.clone(), entry.clone())],
        };
        let result = git_sparse_patterns(&run, &ScriptedGitFiles::new(tree, None), Hook, dir);
        if data.is_none() {
            assert_eq!(result, Err(Failed("no .git of its own".into())));
        } else {
            assert!(matches!(result, Err(Failed(e)) if e.message.contains(&file.display().to_string())));
        }
        assert!(run.asked().is_empty());
    }
}
