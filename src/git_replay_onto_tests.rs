use super::git_replay_onto::git_replay_onto;
use super::{GitEnvPolicy, Revision, VcsError, VcsFailure};
use std::path::Path;

#[cfg(unix)]
#[test]
fn stalled_replay_answers_past_the_stall_and_is_stopped_at_the_cap() {
    use crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS;
    use crate::stop_test_repo::stop_test_repo;
    use crate::test_temp_dir::TempDir;
    use super::{Expected, ReplayOutcome};
    use std::process::{Command, Stdio};
    use std::time::Duration;

    struct ResetBounds;
    impl Drop for ResetBounds {
        fn drop(&mut self) {
            SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(None));
        }
    }

    for (name, cap, hold, answers) in [("past_stall", 60, 3, true), ("past_cap", 2, 5, false)] {
        let dir = TempDir::new("replay-writer-limit");
        stop_test_repo(&dir.path);
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .args(args)
                .current_dir(&dir.path)
                .stdin(Stdio::null())
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .env_remove("GIT_COMMON_DIR")
                .output()
                .unwrap_or_else(|error| panic!("{name}: git {args:?}: {error}"));
            assert!(output.status.success(), "{name}: git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
            String::from_utf8(output.stdout).unwrap_or_else(|error| panic!("{name}: {error}")).trim().to_owned()
        };
        git(&["config", "user.name", "Test User"]);
        git(&["config", "user.email", "test@example.invalid"]);
        std::fs::write(dir.join(".gitattributes"), "a.txt merge=hold\n")
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        std::fs::write(dir.join("a.txt"), "one\ntwo\nthree\nfour\nfive\n")
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        let base = Revision(git(&["rev-parse", "HEAD"]));
        git(&["checkout", "-qb", "topic"]);
        std::fs::write(dir.join("a.txt"), "topic\ntwo\nthree\nfour\nfive\n")
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        git(&["commit", "-qam", "topic"]);
        let tip = Revision(git(&["rev-parse", "HEAD"]));
        git(&["checkout", "-q", "--detach", &base.0]);
        std::fs::write(dir.join("a.txt"), "one\ntwo\nthree\nfour\nonto\n")
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        git(&["commit", "-qam", "onto"]);
        let onto = Revision(git(&["rev-parse", "HEAD"]));
        let marker = dir.join("driver-ran");
        let quoted = marker.to_str().unwrap_or_else(|| panic!("{name}: marker path is not UTF-8")).replace('\'', "'\\''");
        git(&["config", "merge.hold.driver", &format!("touch '{quoted}'; sleep {hold}; exit 0")]);

        let result = {
            let _reset = ResetBounds;
            SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(cap)))));
            git_replay_onto(GitEnvPolicy::Lifecycle, &dir.path, &base, "refs/heads/topic", &onto, &base)
        };
        assert!(marker.exists(), "{name}: merge driver did not run");
        if answers {
            let Ok(ReplayOutcome::Moves(moves)) = result else {
                panic!("{name}: expected moves, got {result:?}");
            };
            assert_eq!(moves.len(), 1, "{name}");
            assert_eq!(moves[0].name, "refs/heads/topic", "{name}");
            assert_eq!(moves[0].expected, Expected::At(tip), "{name}");
            let new = moves[0].new.as_ref().unwrap_or_else(|| panic!("{name}: missing new commit"));
            assert_eq!(git(&["show", &format!("{}:a.txt", new.0)]), "one\ntwo\nthree\nfour\nonto", "{name}");
        } else {
            assert_eq!(result, Err(VcsError::Unavailable), "{name}");
        }
    }
}

#[test]
fn git_replay_onto_refuses_before_any_run() {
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
            Err(VcsError::Failed(VcsFailure::new(message, None))),
            "{base:?} {tip_ref:?} {onto:?} {attributes_from:?}"
        );
    }
}
