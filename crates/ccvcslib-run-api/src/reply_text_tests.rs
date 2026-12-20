// codechi:test zut
use crate::git_reply::GitReply;
use crate::reply_text::reply_text;
use ccvcslib_data::{VcsError, VcsFailure};

#[test]
fn unit_a_success_is_lossy_utf8_without_trimming() {
    assert_eq!(reply_text(GitReply::Ok(vec![b' ', b'a', 0xff, b'\n'])), Ok(" a\u{fffd}\n".into()));
}

#[test]
fn unit_a_failures_use_error_mapping() {
    assert_eq!(reply_text(GitReply::Unavailable), Err(VcsError::Unavailable));
    assert_eq!(
        reply_text(GitReply::Exit {
            status: Some(128),
            stderr: "Not a git repository".into(),
            args: Vec::new(),
            signal: None,
        }),
        Err(VcsError::NotAWorkingCopy)
    );
    assert_eq!(
        reply_text(GitReply::Exit { status: Some(2), stderr: " bad \n".into(), args: Vec::new(), signal: None }),
        Err(VcsError::Failed(VcsFailure::new("bad", Some(2))))
    );
}
