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

#[test]
fn git_replay_onto_asks_no_lock_paths() {
    use super::git_replay_usage_tests::PROBES;
    use ccvcslib_data::{Expected, RefMove, ReplayOutcome};
    use ccvcslib_run_api::{GitAsked, GitScripted, scripted_output};

    let _guard = PROBES.lock().unwrap();
    let update = format!("update refs/heads/topic {} {}\n", "4".repeat(40), "5".repeat(40));
    let run = ScriptedGitRun::new(vec![
        GitScripted::Program(Ok("replay-onto-no-locks".into())),
        GitScripted::Output(Ok(scripted_output(129, b"", b"git replay --ref-action"))),
        GitScripted::Output(Ok(scripted_output(0, update.as_bytes(), b""))),
    ]);
    assert_eq!(
        git_replay_onto(
            &run, GitEnvPolicy::Lifecycle, Path::new("repo"), &Revision("1".repeat(40)),
            "refs/heads/topic", &Revision("2".repeat(40)), &Revision("3".repeat(40)),
        ),
        Ok(ReplayOutcome::Moves(vec![RefMove {
            name: "refs/heads/topic".into(),
            expected: Expected::At(Revision("5".repeat(40))),
            new: Some(Revision("4".repeat(40))),
        }]))
    );
    let [GitAsked::Program, GitAsked::Output(probe), GitAsked::Output(_)] = &run.asked()[..] else {
        panic!("expected only program lookup, usage probe and replay")
    };
    assert!(probe.args.ends_with(&["replay".into(), "-h".into()]));
}
