// codechi:test zut
use crate::commit_object;
use ccvcslib_data::{Revision, VcsError};

const ID: &str = "abcdefabcdefabcdefabcdefabcdefabcdefabcd";

#[test]
fn commit_object_returns_a_commits_stored_bytes_or_fails() {
    let not_a_commit = || Err(VcsError::Failed("not a commit".into()));
    let unexpected = || Err(VcsError::Failed("unexpected cat-file answer".into()));
    let rows: Vec<(&str, String, &str, Result<&str, VcsError>)> = vec![
        ("a commit found", format!("{ID} commit 4\ntree\n"), ID, Ok("tree")),
        ("an uppercase id", format!("{ID} commit 2\nab\n"), "ABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCD", Ok("ab")),
        ("missing", format!("{ID} missing\n"), ID, not_a_commit()),
        ("a tag", format!("{ID} tag 2\nab\n"), ID, not_a_commit()),
        ("a tree", format!("{ID} tree 2\nab\n"), ID, not_a_commit()),
        ("another id", format!("{ID} commit 2\nab\n"), "1111111111111111111111111111111111111111", unexpected()),
        ("a size past the end", format!("{ID} commit 9\nab\n"), ID, unexpected()),
    ];
    for (name, stdout, commit, expected) in rows {
        let actual = commit_object(stdout.as_bytes(), &Revision(commit.into()));
        assert_eq!(actual, expected.map(str::as_bytes), "{name}");
    }
}
