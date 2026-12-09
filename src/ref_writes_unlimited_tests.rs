//! Ref writes outlast git's shortened stall and total bounds, but still honor a caller's deadline.
//! These integration tests live in src to reach the crate-private, thread-local shortened bounds seam.

use crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS;
use crate::stop_test_deadlines::STOP_DEADLINES;
use crate::stop_test_repo::stop_test_repo;
use crate::test_temp_dir::TempDir;
use crate::{CallControl, Expected, GitVcs, MoveRefsOutcome, RefMove, Revision, Stop, Vcs, VcsError};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

/// The shortened stall limit `repo` sets: a `GitLimit::Bounded` git call is stopped as hung after this long stuck.
const STALL: Duration = Duration::from_secs(1);

struct ResetBounds;
impl Drop for ResetBounds {
    fn drop(&mut self) {
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(None));
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git").args(args).current_dir(dir).stdin(Stdio::null()).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn repo(sleep_seconds: u64) -> (TempDir, Revision, ResetBounds) {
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
    (dir, head, ResetBounds)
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
    // Every deadline above the 1 s shortened stall runs (3 s, 10 s), each checked. An attempt counts only when the
    // hook's `hook-ran` mtime is earlier than the call's start plus the deadline less the stall: a call under the
    // stall limit would then have stopped the silent hook before the deadline, so it could not answer Stopped.
    // Locks are checked on every attempt where the hook ran. At least one attempt must count; a stop that comes
    // before or soon after the hook under load only moves the count to the next.
    let mut counted = false;
    for deadline in STOP_DEADLINES.into_iter().filter(|d| *d > STALL) {
        let (dir, head, _reset) = repo(12);
        let control = CallControl::default().deadline(deadline);
        let call_start = SystemTime::now();
        let result = GitVcs::default().under(control).move_refs(&dir.path, &moves(&head), None);
        assert!(matches!(&result, Err(VcsError::Stopped { stop: Stop::DeadlinePassed, .. })),
            "expected deadline stop at {deadline:?}, got {result:?}");
        let Err(VcsError::Stopped { locks_left, .. }) = result else { unreachable!() };
        let values: Vec<_> = ["refs/heads/a", "refs/heads/b"].iter()
            .map(|name| git(&dir.path, &["for-each-ref", "--format=%(objectname)", name])).collect();
        assert!(values == ["", ""] || values == [head.0.as_str(), head.0.as_str()], "non-atomic refs: {values:?}");
        let Ok(hook_ran) = std::fs::metadata(dir.join(".git/hook-ran")).and_then(|meta| meta.modified()) else {
            continue;
        };
        for lock in locks(&dir.join(".git")) {
            assert!(locks_left.contains(&lock), "unreported lock: {}", lock.display());
        }
        counted |= hook_ran < call_start + deadline - STALL;
    }
    assert!(counted, "the hook never ran over {STALL:?} before the stop, at any deadline");
}
