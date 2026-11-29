//! Unit tests of `git_replay_onto`'s refusals, which answer before git runs.

use super::git_replay_onto::git_replay_onto;
use super::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use std::path::Path;

#[test]
fn git_replay_onto_refuses_before_any_run() {
    // A folder that does not exist: a git run there would answer Unavailable, not these.
    let dir = Path::new("/nonexistent/ccvcslib");
    let (id, short) = (Revision("1".repeat(40)), Revision("abc".into()));
    for (base, tip_ref, onto, attributes_from, message) in [
        (&short, "refs/heads/topic", &id, &id, "not a revision id"),
        (&id, "refs/heads/topic", &short, &id, "not a revision id"),
        (&id, "refs/heads/topic", &id, &short, "not a revision id"),
        (&id, "heads/topic", &id, &id, "not a full ref name"),
        (&id, "-x", &id, &id, "not a full ref name"),
        (&id, "refs/heads/a\nb", &id, &id, "ref name holds a NUL or line break: \"refs/heads/a\\nb\""),
    ] {
        assert_eq!(
            git_replay_onto(GitEnvPolicy::Lifecycle, dir, base, tip_ref, onto, attributes_from),
            Err(VcsError::Failed(VcsFailure { message: message.into(), exit_status: None })),
            "{base:?} {tip_ref:?} {onto:?} {attributes_from:?}"
        );
    }
}
