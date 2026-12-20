// codechi:test zut
use super::check_request;
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitRun};
use std::path::Path;
use crate::git_remote_refs;
use ccvcslib_data::{GitEnvPolicy::Lifecycle, RefValue, Revision, VcsError, VcsFailure};

#[test]
fn git_remote_refs_contract() {
    let dir = Path::new("repo");
    for (remote, patterns) in [("", vec![]), ("-x", vec![]), ("a\0b", vec![]), ("origin", vec!["main".into(), "-h".into()])] {
        let run = ScriptedGitRun::new(vec![]);
        let error = if patterns.is_empty() { "not a usable remote name" } else { "not a usable ref pattern" };
        assert_eq!(git_remote_refs(&run, Lifecycle, dir, remote, &patterns), Err(VcsError::Failed(error.into())), "{remote:?}");
        assert!(run.asked().is_empty(), "{remote:?}");
    }
    let head = RefValue { name: "HEAD".into(), id: Revision("1111111111111111111111111111111111111111".into()) };
    let tag = RefValue { name: "refs/tags/v".into(), id: Revision("2222222222222222222222222222222222222222".into()) };
    let tags = "2222222222222222222222222222222222222222\trefs/tags/v\n1111111111111111111111111111111111111111\trefs/tags/v^{}\n";
    let unknown = GitReply::Exit { status: Some(128), stderr: "unknown".into(), signal: None, args: vec![] };
    for (case, patterns, reply, answer, suffix) in [
        ("all", vec![], GitReply::Ok(format!("1111111111111111111111111111111111111111\tHEAD\n{tags}").into_bytes()), Ok(vec![head, tag.clone()]), vec![]),
        ("matched", vec!["v".into(), "v^{}".into()], GitReply::Ok(tags.into()), Ok(vec![tag]), vec!["v", "v^{}"]),
        ("unknown", vec![], unknown, Err(VcsError::Failed(VcsFailure::new("unknown", Some(128)))), vec![]),
    ] {
        let run = ScriptedGitRun::new(vec![GitScripted::Reply(Ok(reply))]);
        assert_eq!(git_remote_refs(&run, Lifecycle, dir, "origin", &patterns), answer, "{case}");
        let mut args = vec!["-c", "diff.autoRefreshIndex=false", "ls-remote", "--end-of-options", "origin"];
        args.extend(suffix);
        let [GitAsked::Reply(req)] = &run.asked()[..] else { panic!("{case}") };
        check_request(case, req, &args, GitLimit::Unlimited, None);
    }
}
