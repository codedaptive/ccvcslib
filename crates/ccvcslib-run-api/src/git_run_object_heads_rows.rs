use crate::{GitAsked, GitLimit, GitReply, GitRequest, GitRun, GitRunFixture, GitScripted};
use ccvcslib_data::{GitEnvPolicy, VcsError};

pub(crate) fn git_run_object_heads_rows(fixture: &impl GitRunFixture) {
    let abc = "8baef1b4abc478178b004d62031cf7fe6db6f903";
    let x = "587be6b4c3f93f93c489c0111bba5596147a26cb";
    let empty = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
    let missing = "0000000000000000000000000000000000000000";
    for (content, id) in [("abc\n", abc), ("x\n", x), ("", empty)] {
        let request = GitRequest::new(
            fixture.cwd(), &["hash-object", "-w", "--stdin"], GitEnvPolicy::Lifecycle,
            &[], Some(content.as_bytes()), GitLimit::BoundedWrite,
        );
        let reply = GitReply::Ok(format!("{id}\n").into_bytes());
        let runner = fixture.runner(vec![GitScripted::Reply(Ok(reply.clone()))]);
        assert_eq!(runner.reply(&request), Ok(reply), "write {id}");
    }

    let a = format!("{abc} blob 4\nabc\n\n");
    let b = format!("{x} blob 2\nx\n\n");
    let rows = [
        ("longer", format!("{abc}\n"), 3, a.clone(), Some(vec![b"abc".to_vec()])),
        ("shorter", format!("{x}\n"), 3, b.clone(), Some(vec![b"x\n".to_vec()])),
        ("exact", format!("{abc}\n"), 4, a.clone(), Some(vec![b"abc\n".to_vec()])),
        ("empty", format!("{empty}\n"), 3, format!("{empty} blob 0\n\n"), Some(vec![vec![]])),
        ("zero", format!("{abc}\n{x}\n"), 0, format!("{a}{b}"), Some(vec![vec![], vec![]])),
        ("missing", format!("{missing}\n"), 0, format!("{missing} missing\n"), None),
        ("repeat", format!("{x}\n{x}\n"), 1, format!("{b}{b}"), Some(vec![b"x".to_vec(), b"x".to_vec()])),
        ("overlong", format!("{}\n", "a".repeat(1100)), 3, "a".repeat(1100), None),
    ];
    for (name, stdin, max_bytes, stdout, expected) in rows {
        let runner = fixture.runner(vec![GitScripted::Batch(Ok(stdout.into_bytes()))]);
        let request = GitRequest::new(
            fixture.cwd(), &["cat-file", "--batch"], GitEnvPolicy::Lifecycle,
            &[], Some(stdin.as_bytes()), GitLimit::Unlimited,
        );
        let result = runner.object_heads(&request, max_bytes);
        match expected {
            Some(heads) => assert_eq!(result, Ok(heads), "{name}"),
            None if name == "overlong" => {
                assert_eq!(result, Err(VcsError::Failed("cat-file: header too long".into())), "{name}");
            }
            None => assert!(matches!(result, Err(VcsError::Failed(_))), "{name}: {result:?}"),
        }
        if let Some(calls) = fixture.asked(&runner) {
            let [GitAsked::ObjectHeads(actual, limit)] = calls.as_slice() else {
                panic!("{name}: unexpected calls {calls:?}");
            };
            assert_eq!(actual.args, request.args, "{name}");
            assert_eq!(actual.stdin, request.stdin, "{name}");
            assert_eq!(actual.limit, request.limit, "{name}");
            assert_eq!(*limit, max_bytes, "{name}");
        }
    }
}
