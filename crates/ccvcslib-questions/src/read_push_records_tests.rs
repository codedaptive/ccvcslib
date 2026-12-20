// codechi:test zut
use super::read_push_records::read_push_records;
use ccvcslib_data::{PushCheck, PushOutcome, PushRefusal, RefPush, Revision, VcsError, VcsFailure};

/// One case: its name, git's exit status, git's stdout, and the answer.
type Row<'a> = (&'a str, Option<i32>, &'a [u8], Result<Vec<PushOutcome>, VcsError>);

#[test]
fn read_push_records_answers_in_push_order_or_fails() {
    let push = |name: &str| RefPush {
        local: Some(Revision("a".repeat(40))),
        remote_ref: name.into(),
        check: PushCheck::FastForwardOnly,
    };
    let pushes = [push("refs/heads/a"), push("refs/heads/b")];
    let both = b"To /tmp/remote.git\n!\tx:refs/heads/b\t[rejected] (non-fast-forward)\n*\tx:refs/heads/a\t[new branch]\nDone\n";
    let only_b = b"To /tmp/remote.git\n=\tx:refs/heads/b\t[up to date]\nDone\n";
    let stderr = b"error: failed to push some refs to '/tmp/remote.git'\n";
    let rows: [Row; 5] = [
        (
            "all records, exit 1, push order",
            Some(1),
            both,
            Ok(vec![PushOutcome::Pushed, PushOutcome::Refused(PushRefusal::NotFastForward)]),
        ),
        (
            "all records, ended by a signal",
            None,
            both,
            Err(VcsError::Failed(VcsFailure::new("error: failed to push some refs to '/tmp/remote.git'", None))),
        ),
        (
            "missing record, exit 1",
            Some(1),
            only_b,
            Err(VcsError::Failed(VcsFailure::new("error: failed to push some refs to '/tmp/remote.git'", Some(1)))),
        ),
        ("missing record, exit 0", Some(0), only_b, Err(VcsError::Failed("no push record for refs/heads/a".into()))),
        ("nothing, exit 0", Some(0), b"", Err(VcsError::Failed("no push record for refs/heads/a".into()))),
    ];
    for (name, status, stdout, answer) in rows {
        assert_eq!(read_push_records(status, stdout, stderr, &pushes), answer, "{name}");
    }
}
