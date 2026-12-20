// codechi:test zut
//! Unit tests of `git_message_with_trailers`' refusals, which answer before git runs.

use super::git_message_with_trailers::git_message_with_trailers;
use ccvcslib_data::{GitEnvPolicy, VcsError};

#[test]
fn git_message_with_trailers_refuses_before_any_run() {
    // Each input would otherwise reach git, which formats it and answers Ok.
    for (message, key, value) in [
        ("m\0", "Key", "value"),
        ("m", "", "value"),
        ("m", "-Key", "value"),
        ("m", "Ke:y", "value"),
        ("m", "Ke=y", "value"),
        ("m", "Ke\ny", "value"),
        ("m", "Ke\ry", "value"),
        ("m", "Ke\0y", "value"),
        ("m", "Key", "val\nue"),
        ("m", "Key", "val\rue"),
        ("m", "Key", "val\0ue"),
    ] {
        let answer = git_message_with_trailers(GitEnvPolicy::Lifecycle, message, &[(key.into(), value.into())]);
        let Err(VcsError::Failed(failure)) = &answer else { panic!("{message:?} {key:?} {value:?}: {answer:?}") };
        assert_eq!(failure.exit_status, None, "{message:?} {key:?} {value:?}");
    }
}
