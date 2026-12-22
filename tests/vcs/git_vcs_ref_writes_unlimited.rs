// codechi:test zit

use ccvcslib_git_run::SHORTENED_GIT_BOUNDS;
use ccvcslib_git_run::ShortenedGitBoundsReset;
use ccvcslib_git_run::STOP_DEADLINES;
use ccvcslib_git_run::stop_test_repo;
use ccvcslib_git_run::TempDir;
use ccvcslib::{CallControl, Expected, GitVcs, MoveRefsOutcome, RefMove, Revision, Stop, Vcs, VcsError};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const STALL: Duration = Duration::from_secs(1);

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git").args(args).current_dir(dir).stdin(Stdio::null()).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn repo(sleep_seconds: u64) -> (TempDir, Revision, ShortenedGitBoundsReset) {
    let dir = TempDir::new("ref-writes-unlimited");
    stop_test_repo(&dir.path);
    git(&dir.path, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid",
        "-c", "core.hooksPath=/dev/null", "commit", "-q", "--allow-empty", "-m", "base"]);
    let head = Revision(git(&dir.path, &["rev-parse", "HEAD"]));
    git(&dir.path, &["-c", "core.hooksPath=/dev/null", "branch", "destination"]);
    let hooks = dir.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("reference-transaction");
    let script = format!(concat!(
        "#!/bin/sh\ncat >/dev/null\nif [ \"$1\" = prepared ]; then\n",
        "  touch .git/hook-ran\n  exec sleep {}\nfi\nexit 0\n",
    ), sleep_seconds);
    std::fs::write(&hook, script).unwrap();
    std::fs::set_permissions(hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    git(&dir.path, &["config", "--local", "core.hooksPath", hooks.to_str().unwrap()]);
    SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((STALL, Duration::from_secs(2)))));
    (dir, head, ShortenedGitBoundsReset)
}

fn moves(head: &Revision) -> [RefMove; 2] {
    ["refs/heads/a", "refs/heads/b"].map(|name| RefMove {
        name: name.into(), expected: Expected::MustNotExist, new: Some(head.clone()),
    })
}

fn locks(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { found.extend(locks(&path)); }
        else if path.extension().is_some_and(|ext| ext == "lock") { found.push(path); }
    }
    found
}

#[test]
fn move_refs_outlasts_both_bounds() {
    let (dir, head, _reset) = repo(3);
    let result = GitVcs::default().move_refs(&dir.path, &moves(&head), None);
    assert!(dir.join(".git/hook-ran").exists(), "prepared hook did not run");
    assert_eq!(result, Ok(MoveRefsOutcome::Moved));
    for name in ["refs/heads/a", "refs/heads/b"] {
        assert_eq!(git(&dir.path, &["for-each-ref", "--format=%(objectname)", name]), head.0);
    }
    assert_eq!(locks(&dir.join(".git")), Vec::<PathBuf>::new());
}

#[test]
fn put_on_branch_outlasts_both_bounds() {
    let (dir, _, _reset) = repo(3);
    let result = GitVcs::default().put_on_branch(&dir.path, "refs/heads/destination", None);
    assert!(dir.join(".git/hook-ran").exists(), "prepared hook did not run for symbolic-ref");
    assert_eq!(result, Ok(()));
    assert_eq!(git(&dir.path, &["symbolic-ref", "HEAD"]), "refs/heads/destination");
    assert!(!dir.join(".git/HEAD.lock").exists());
    assert_eq!(locks(&dir.join(".git")), Vec::<PathBuf>::new());
}

#[test]
fn move_refs_deadline_preserves_atomicity_and_names_locks() {
    let mut counted = false;
    for _ in 0..3 {
        for deadline in STOP_DEADLINES.into_iter().filter(|d| *d > STALL) {
            let (dir, head, _reset) = repo(12);
            let result = GitVcs::default().under(CallControl::default().deadline(deadline))
                .move_refs(&dir.path, &moves(&head), None);
            let Err(VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left }) = result else {
                panic!("expected deadline stop at {deadline:?}, got {result:?}");
            };
            let values: Vec<_> = ["refs/heads/a", "refs/heads/b"].iter()
                .map(|name| git(&dir.path, &["for-each-ref", "--format=%(objectname)", name])).collect();
            assert!(values == ["", ""] || values == [head.0.as_str(), head.0.as_str()], "non-atomic refs: {values:?}");
            if !dir.join(".git/hook-ran").exists() {
                continue;
            }
            counted = true;
            for lock in locks(&dir.join(".git")) {
                assert!(locks_left.contains(&lock), "unreported lock: {}", lock.display());
            }
        }
        if counted {
            break;
        }
    }
    assert!(counted, "the stop came before the hook ran at every deadline, in every round");
}
