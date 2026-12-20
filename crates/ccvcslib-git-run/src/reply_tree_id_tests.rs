// codechi:test zut
//! Unit tests of `reply_tree_id` over replies written out by hand.

use ccvcslib_run_api::GitReply;
use super::reply_tree_id::reply_tree_id;
use ccvcslib_data::{Revision, VcsError, VcsFailure};

#[test]
fn reply_tree_id_answers_one_full_id_line() {
    let sha1 = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let sha256 = "6ef19b41225c5369f1c104d45d8d85efa9b057b53b14b4b9b939dd74decc5321";
    let failed = |message: &str, exit_status| Err(VcsError::Failed(VcsFailure::new(message, exit_status)));
    for (reply, expected) in [
        (GitReply::Ok(format!("{sha1}\n").into_bytes()), Ok(Revision(sha1.into()))),
        (GitReply::Ok(sha256.as_bytes().to_vec()), Ok(Revision(sha256.into()))),
        (GitReply::Ok(b"abc\n".to_vec()), failed("write-tree answered no tree id: \"abc\"", None)),
        (
            GitReply::Exit {
                status: Some(128),
                stderr: "fatal: git-write-tree: error building trees\n".into(),
                args: Vec::new(),
                signal: None,
            },
            failed("fatal: git-write-tree: error building trees", Some(128)),
        ),
    ] {
        assert_eq!(reply_tree_id(reply.clone()), expected, "{reply:?}");
    }
}
