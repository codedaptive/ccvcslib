// codechi:test zut
//! Unit tests of `commit_tree_refusals`, which answers before any git process starts.

use super::commit_tree_refusals::commit_tree_refusals;
use ccvcslib_data::{Person, Revision, VcsError};

#[test]
fn commit_tree_refusals_refuses_each_input() {
    let id = Revision("1".repeat(40));
    let short = Revision("abc".into());
    let bad = Person { name: "a<b".into(), email: "e@x".into(), date: "1 +0000".into() };
    for (tree, parents, message, author, committer, expected) in [
        (&short, vec![], "m", None, None, Some("not a revision id")),
        (&id, vec![id.clone(), short.clone()], "m", None, None, Some("not a revision id")),
        (&id, vec![], "m\0", None, None, Some("message contains NUL")),
        (&id, vec![], "m", Some(&bad), None, None),
        (&id, vec![], "m", None, Some(&bad), None),
    ] {
        let answer = commit_tree_refusals(tree, &parents, message, author, committer);
        let Err(VcsError::Failed(failure)) = &answer else { panic!("{tree:?} {parents:?} {message:?}: {answer:?}") };
        assert_eq!(failure.exit_status, None, "{answer:?}");
        if let Some(expected) = expected {
            assert_eq!(failure.message, expected);
        }
    }
}
