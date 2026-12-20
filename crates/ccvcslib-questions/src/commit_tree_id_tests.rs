// codechi:test zut
//! Unit tests of `commit_tree_id`, which reads the commit id out of a `git commit-tree` reply.

use super::commit_tree_id::commit_tree_id;
use ccvcslib_run_api::GitReply;
use ccvcslib_data::{Revision, VcsError};

/// A row: its label, the reply, and the id expected or the words and exit status of the Failed expected.
type Row<'a> = (&'a str, GitReply, Result<&'a str, (&'a [&'a str], Option<i32>)>);

#[test]
fn commit_tree_id_reads_one_full_id() {
    let exit = GitReply::Exit { status: Some(128), stderr: "fatal: bad tree".into(), args: vec![], signal: None };
    let rows: [Row; 3] = [
        (
            "full id",
            GitReply::Ok(b"0123456789abcdef0123456789abcdef01234567\n".to_vec()),
            Ok("0123456789abcdef0123456789abcdef01234567"),
        ),
        ("short answer", GitReply::Ok(b"abc\n".to_vec()), Err((&["commit-tree answered no commit id", "abc"], None))),
        ("exit 128", exit, Err((&["fatal: bad tree"], Some(128)))),
    ];
    let mut wrong = Vec::new();
    for (row, reply, expected) in rows {
        let answer = commit_tree_id(reply);
        let right = match (&answer, &expected) {
            (Ok(got), Ok(want)) => *got == Revision((*want).into()),
            (Err(VcsError::Failed(failure)), Err((words, status))) => {
                failure.exit_status == *status && words.iter().all(|word| failure.message.contains(word))
            }
            _ => false,
        };
        if !right {
            wrong.push(format!("{row}: got {answer:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
