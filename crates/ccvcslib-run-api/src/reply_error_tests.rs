// codechi:test zut
use crate::git_reply::GitReply;
use crate::reply_error::reply_error;
use ccvcslib_data::{VcsError, VcsFailure};

#[test]
fn unit_a_status_128_not_a_repository_is_case_insensitive() {
    assert_eq!(
        reply_error(GitReply::Exit {
            status: Some(128),
            stderr: "fatal: NOT A GIT REPOSITORY\n".into(),
            args: Vec::new(),
            signal: None,
        }),
        VcsError::NotAWorkingCopy
    );
}

#[test]
fn unit_a_other_exits_are_trimmed_failures_carrying_the_status() {
    let batch = vec!["cat-file".to_string(), "--batch".to_string()];
    let killed =
        {
            let mut value = VcsFailure::new("", None);
            value.message = "killed".into();
            value.exit_status = None;
            value.args = batch.clone();
            value.signal = Some(9);
            value.os_error = None;
            value
        };
    let rows = [
        (
            Some(1),
            None,
            vec![],
            "  not a git repository \n",
            VcsError::Failed(VcsFailure::new("not a git repository", Some(1))),
        ),
        (
            None,
            None,
            vec![],
            "  not a git repository \n",
            VcsError::Failed(VcsFailure::new("not a git repository", None)),
        ),
        (
            Some(128),
            None,
            vec![],
            "  fatal: bad object \n",
            VcsError::Failed(VcsFailure::new("fatal: bad object", Some(128))),
        ),
        (None, Some(9), batch, " killed\n", VcsError::Failed(killed)),
    ];
    for (status, signal, args, stderr, expected) in rows {
        assert_eq!(
            reply_error(GitReply::Exit { status, stderr: stderr.into(), args, signal }),
            expected,
            "{status:?} {signal:?} {stderr:?}"
        );
    }
}

#[test]
fn a_failed_reply_preserves_the_failure_without_an_exit_code() {
    let failure = VcsFailure::from("the system did not report git's exit");
    assert_eq!(
        reply_error(GitReply::Failed(failure)),
        VcsError::Failed(VcsFailure::new("the system did not report git's exit", None))
    );
}

#[test]
fn unit_a_unavailable_and_not_a_working_copy_are_preserved() {
    let rows = [
        (GitReply::Unavailable, VcsError::Unavailable),
        (GitReply::NotAWorkingCopy, VcsError::NotAWorkingCopy),
    ];
    for (reply, expected) in rows {
        let row = format!("{reply:?} -> {expected:?}");
        assert_eq!(reply_error(reply), expected, "{row}");
    }
}

#[test]
fn unit_a_success_used_as_error_means_empty_answer() {
    assert_eq!(reply_error(GitReply::Ok(vec![])), VcsError::Failed("empty answer".into()));
}
