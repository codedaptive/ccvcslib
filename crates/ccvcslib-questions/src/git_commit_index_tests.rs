// codechi:test zut
//! Unit tests of `git_commit_index`'s refusals, which answer before git runs.

use super::git_commit_index::git_commit_index;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

#[test]
fn refuses_an_empty_or_multi_line_identity_or_a_nul_message_before_git_runs() {
    let dir = Path::new("/nonexistent-ccvcslib-dir");
    for (name, email, message) in [
        ("", "a@b", "m"),
        ("n", "", "m"),
        ("n\nx", "a@b", "m"),
        ("n", "a\nb", "m"),
        ("n\rx", "a@b", "m"),
        ("n", "a\rb", "m"),
        ("n\0x", "a@b", "m"),
        ("n", "a\0b", "m"),
        ("n", "a@b", "m\0"),
    ] {
        let answer = git_commit_index(GitEnvPolicy::Lifecycle, dir, name, email, message);
        assert!(matches!(answer, Err(VcsError::Failed(_))), "{name:?} {email:?} {message:?}: {answer:?}");
    }
}
