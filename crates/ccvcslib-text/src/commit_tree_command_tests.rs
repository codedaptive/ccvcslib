// codechi:test zut
//! Unit tests of `commit_tree_command`, which builds one `git commit-tree` run's args and env without running git.

use super::commit_tree_command::commit_tree_command;
use ccvcslib_data::{Person, Revision, VcsError};

type Expected = Option<(Vec<&'static str>, Vec<(&'static str, Option<&'static str>)>)>;
/// A row: its label, the parents, the author, the committer, the sign flag, and the args and env expected (None:
/// Failed).
type Row<'a> = (&'a str, &'a [Revision], Option<&'a Person>, Option<&'a Person>, bool, Expected);

#[test]
fn commit_tree_command_builds_args_and_env() {
    let tree = Revision("tree-id".into());
    let parents = [Revision("parent-a".into()), Revision("parent-b".into())];
    let ann = Person { name: "Ann".into(), email: "ann@x".into(), date: "1 +0000".into() };
    let bad = Person { name: "a<b".into(), email: "e@x".into(), date: "1 +0000".into() };
    let stored =
        [("GIT_NO_REPLACE_OBJECTS", Some("1")), ("GIT_GRAFT_FILE", Some("/dev/null")), ("GIT_ADVICE", Some("0"))];
    let absent_author = [("GIT_AUTHOR_NAME", None), ("GIT_AUTHOR_EMAIL", None), ("GIT_AUTHOR_DATE", None)];
    let absent_committer = [("GIT_COMMITTER_NAME", None), ("GIT_COMMITTER_EMAIL", None), ("GIT_COMMITTER_DATE", None)];
    let ann_author =
        [("GIT_AUTHOR_NAME", Some("Ann")), ("GIT_AUTHOR_EMAIL", Some("ann@x")), ("GIT_AUTHOR_DATE", Some("1 +0000"))];
    let ann_committer = [
        ("GIT_COMMITTER_NAME", Some("Ann")),
        ("GIT_COMMITTER_EMAIL", Some("ann@x")),
        ("GIT_COMMITTER_DATE", Some("1 +0000")),
    ];
    let rows: [Row; 4] = [
        (
            "signed, no parents, both absent",
            &[],
            None,
            None,
            true,
            Some((
                vec!["commit-tree", "-S", "-F", "-", "--end-of-options", "tree-id"],
                [stored.as_slice(), &absent_author, &absent_committer].concat(),
            )),
        ),
        (
            "unsigned, two parents, both given",
            &parents,
            Some(&ann),
            Some(&ann),
            false,
            Some((
                vec![
                    "commit-tree", "--no-gpg-sign", "-p", "parent-a", "-p", "parent-b", "-F", "-", "--end-of-options",
                    "tree-id",
                ],
                [stored.as_slice(), &ann_author, &ann_committer].concat(),
            )),
        ),
        ("refused author", &[], Some(&bad), None, false, None),
        ("refused committer", &[], None, Some(&bad), true, None),
    ];
    let mut wrong = Vec::new();
    for (row, parents, author, committer, sign, expected) in rows {
        let answer = commit_tree_command(&tree, parents, author, committer, sign);
        let right = match (&answer, &expected) {
            (Ok(got), Some(want)) => got == want,
            (Err(VcsError::Failed(failure)), None) => failure.exit_status.is_none(),
            _ => false,
        };
        if !right {
            wrong.push(format!("{row}: got {answer:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
