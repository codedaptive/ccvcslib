use crate::git_reply::GitReply;
use crate::reply_error::reply_error;
use crate::{VcsError, VcsFailure};

#[test]
fn unit_a_status_128_no_working_copy_is_case_insensitive() {
    for stderr in [
        "fatal: NOT A GIT REPOSITORY\n",
        "fatal: gitfile does not point to a valid repository: C:/x/.git",
        "fatal: GitFile Does Not Point To A Valid Repository: C:/x/.git\n",
    ] {
        assert_eq!(
            reply_error(GitReply::Exit {
                status: Some(128),
                stderr: stderr.into(),
                args: Vec::new(),
                signal: None,
            }),
            VcsError::NotAWorkingCopy,
            "{stderr:?}"
        );
    }
}

#[test]
fn unit_a_other_exits_are_trimmed_failures_carrying_the_status() {
    let batch = vec!["cat-file".to_string(), "--batch".to_string()];
    let killed =
        VcsFailure { message: "killed".into(), exit_status: None, args: batch.clone(), signal: Some(9), os_error: None };
    let rows = [
        (
            Some(1),
            None,
            vec![],
            "  not a git repository \n",
            VcsError::Failed(VcsFailure::new("not a git repository", Some(1))),
        ),
        (
            Some(1),
            None,
            vec![],
            "  fatal: gitfile does not point to a valid repository: C:/x/.git \n",
            VcsError::Failed(VcsFailure::new("fatal: gitfile does not point to a valid repository: C:/x/.git", Some(1))),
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
        (
            Some(128),
            None,
            vec![],
            " fatal: bad revision 'x'\n",
            VcsError::Failed(VcsFailure::new("fatal: bad revision 'x'", Some(128))),
        ),
        (
            Some(128),
            None,
            vec![],
            "fatal: invalid gitfile format: C:/x/.git\n",
            VcsError::Failed(VcsFailure::new("fatal: invalid gitfile format: C:/x/.git", Some(128))),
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
