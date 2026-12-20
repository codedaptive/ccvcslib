// codechi:test zut
use ccvcslib_run_api::GitReply;
use crate::release_tags_reply::release_tags_reply;
use ccvcslib_data::{VcsError, VcsFailure};

#[test]
fn successful_output_is_trimmed_without_losing_inner_lines() {
    assert_eq!(
        release_tags_reply(GitReply::Ok(b"abc\trefs/tags/v1.0.0\n".to_vec())),
        Ok("abc\trefs/tags/v1.0.0".into())
    );
    assert_eq!(
        release_tags_reply(GitReply::Ok(b" \nfirst\n second\n \t".to_vec())),
        Ok("first\n second".into())
    );
    assert_eq!(release_tags_reply(GitReply::Ok(b" \n".to_vec())), Ok("".into()));
}

#[test]
fn successful_output_decodes_invalid_utf8_lossily() {
    assert_eq!(release_tags_reply(GitReply::Ok(b" a\xff\n".to_vec())), Ok("a\u{fffd}".into()));
}

#[test]
fn unavailable_and_not_a_working_copy_are_reply_errors() {
    let rows = [
        (GitReply::Unavailable, VcsError::Unavailable),
        (GitReply::NotAWorkingCopy, VcsError::NotAWorkingCopy),
    ];
    for (reply, expected) in rows {
        let row = format!("{reply:?} -> {expected:?}");
        assert_eq!(release_tags_reply(reply), Err(expected), "{row}");
    }
}

#[test]
fn exit_reports_status_and_only_first_stderr_line() {
    assert_eq!(
        release_tags_reply(GitReply::Exit {
            status: Some(128),
            stderr: "fatal: 'origin' does not appear to be a git repository\nfatal: Could not read\n".into(),
            args: Vec::new(),
            signal: None,
        }),
        Err(VcsError::Failed(VcsFailure::new("128: fatal: 'origin' does not appear to be a git repository", Some(128))))
    );
    assert_eq!(
        release_tags_reply(GitReply::Exit { status: Some(2), stderr: "".into(), args: Vec::new(), signal: None }),
        Err(VcsError::Failed(VcsFailure::new("2: ", Some(2))))
    );
}

#[test]
fn signal_exit_uses_signal_as_status() {
    assert_eq!(
        release_tags_reply(GitReply::Exit { status: None, stderr: "killed\n".into(), args: Vec::new(), signal: None }),
        Err(VcsError::Failed("signal: killed".into()))
    );
    let args = vec!["ls-remote".to_string(), "--tags".to_string(), "origin".to_string()];
    assert_eq!(
        release_tags_reply(GitReply::Exit {
            status: None,
            stderr: "killed\n".into(),
            args: args.clone(),
            signal: Some(9),
        }),
        Err(VcsError::Failed({
            let mut value = VcsFailure::new("", None);
            value.message = "signal: killed".into();
            value.exit_status = None;
            value.args = args;
            value.signal = Some(9);
            value.os_error = None;
            value
        }))
    );
}

#[test]
fn not_a_git_repository_is_still_a_failed_remote_query() {
    assert_eq!(
        release_tags_reply(GitReply::Exit {
            status: Some(128),
            stderr: "fatal: not a git repository (or any parent)\n".into(), args: Vec::new(), signal: None,
        }),
        Err(VcsError::Failed(VcsFailure::new("128: fatal: not a git repository (or any parent)", Some(128))))
    );
}
