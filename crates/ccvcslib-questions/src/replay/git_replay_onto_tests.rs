// codechi:test zut
use crate::git_replay_onto;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::ScriptedGitRun;
use std::path::Path;

#[test]
fn git_replay_onto_requests_and_answers() {
    let dir = Path::new("repo");
    let run = ScriptedGitRun::new(vec![]);
    let (id, short) = (Revision("1".repeat(40)), Revision("abc".into()));
    for (base, tip_ref, onto, attributes_from, message) in [
        (&short, "refs/heads/topic", &id, &id, "not a revision id"),
        (&id, "refs/heads/topic", &short, &id, "not a revision id"),
        (&id, "refs/heads/topic", &id, &short, "not a revision id"),
        (&id, "heads/topic", &id, &id, "not a full ref name"),
        (&id, "-x", &id, &id, "not a full ref name"),
        (&id, "refs/heads/a\nb", &id, &id, "ref name holds a NUL or line break: \"refs/heads/a\\nb\""),
        (&id, "refs/heads/a\rb", &id, &id, "ref name holds a NUL or line break: \"refs/heads/a\\rb\""),
        (&id, "refs/heads/a\0b", &id, &id, "ref name holds a NUL or line break: \"refs/heads/a\\0b\""),
    ] {
        assert_eq!(
            git_replay_onto(&run, GitEnvPolicy::Lifecycle, dir, base, tip_ref, onto, attributes_from),
            Err(VcsError::Failed(VcsFailure::new(message, None))),
            "{base:?} {tip_ref:?} {onto:?} {attributes_from:?}"
        );
    }
    assert!(run.asked().is_empty());
}
