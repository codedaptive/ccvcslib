// codechi:test zut
use crate::{GitVcs, Vcs, VcsError};
use std::path::Path;

#[test]
fn git_bytes_only_reached_by_answers_before_git_runs() {
    let dir = Path::new("/nonexistent");
    assert_eq!(GitVcs::default().bytes_only_reached_by(dir, &[]), Ok(0));
    for (refs, message) in [
        (vec!["main"], "not a full ref name"),
        (vec!["heads/main"], "not a full ref name"),
        (vec!["refs/heads/ok", "-x"], "not a full ref name"),
        (vec!["refs/heads/a..b"], "not a plain ref name: 'refs/heads/a..b'"),
        (vec!["refs/heads/a@{1}"], "not a plain ref name: 'refs/heads/a@{1}'"),
        (vec!["refs/heads/a^"], "not a plain ref name: 'refs/heads/a^'"),
        (vec!["refs/heads/a~1"], "not a plain ref name: 'refs/heads/a~1'"),
        (vec!["refs/heads/a:b"], "not a plain ref name: 'refs/heads/a:b'"),
        (vec!["refs/heads/a?"], "not a plain ref name: 'refs/heads/a?'"),
        (vec!["refs/heads/*"], "not a plain ref name: 'refs/heads/*'"),
        (vec!["refs/heads/[ab]"], "not a plain ref name: 'refs/heads/[ab]'"),
        (vec!["refs/heads/a\\b"], "not a plain ref name: 'refs/heads/a\\b'"),
        (vec!["refs/heads/a\0b"], "not a plain ref name: 'refs/heads/a\0b'"),
        (vec!["refs/heads/a b"], "not a plain ref name: 'refs/heads/a b'"),
        (vec!["refs/heads/a\tb"], "not a plain ref name: 'refs/heads/a\tb'"),
        (vec!["refs/heads/ok", "refs/heads/*"], "not a plain ref name: 'refs/heads/*'"),
    ] {
        let refs: Vec<String> = refs.into_iter().map(String::from).collect();
        assert_eq!(GitVcs::default().bytes_only_reached_by(dir, &refs), Err(VcsError::Failed(message.into())), "{refs:?}");
    }
}
