// codechi:test zit
//! Stopped writes report only new locks belonging to the interrupted git run.

use ccvcslib::{CallControl, CancelHandle, Expected, GitVcs, RefMove, Revision, Stop, Vcs, VcsError};
use crate::git_fixture::git_out;
#[cfg(unix)]
use crate::git_fixture::commit_all;
use crate::test_repo::{git, init_repo, TempDir};
use std::path::Path;
use std::time::Duration;

fn stopped<T: std::fmt::Debug>(answer: Result<T, VcsError>, stop: Stop, locks: &[std::path::PathBuf], label: &str) {
    let Err(VcsError::Stopped { stop: actual, locks_left }) = answer else {
        panic!("{label}: expected stopped, got {answer:?}");
    };
    assert_eq!(actual, stop, "{label}");
    assert_eq!(locks_left, locks, "{label}");
}

#[cfg(unix)]
fn hook(path: &Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

// Sleeping scripts need sh on Unix.
#[cfg(unix)]
fn sleeper(path: &Path, marker: &Path, lock: Option<&Path>) {
    use crate::git_vcs_process_cap::shell_quote;
    let create = lock.map_or(String::new(), |p| format!("touch {}\n", shell_quote(p)));
    hook(path, &format!("{create}touch {}\nsleep 300", shell_quote(marker)));
}

fn stalled<T>(marker: &Path, call: impl FnOnce(CallControl) -> T) -> T {
    let handle = CancelHandle::new();
    let watched = handle.clone();
    let marker = marker.to_owned();
    let (finished, done) = std::sync::mpsc::channel::<()>();
    let watcher = std::thread::spawn(move || {
        let until = std::time::Instant::now() + Duration::from_secs(120);
        loop {
            if marker.exists() || std::time::Instant::now() >= until {
                watched.cancel();
                break;
            }
            if done.recv_timeout(Duration::from_millis(10)).is_ok() { break; }
        }
    });
    let answer = call(CallControl::default().cancel(&handle));
    let _ = finished.send(());
    watcher.join().unwrap();
    answer
}

#[cfg(unix)]
fn movement(repo: &Path) -> RefMove {
    RefMove { name: "refs/heads/target".into(), expected: Expected::MustNotExist,
        new: Some(Revision(git_out(repo, &["rev-parse", "HEAD"]))) }
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn move_refs_released_lock() {
    let tmp = TempDir::new("stop-ref-release");
    let repo = init_repo(&tmp.join("repo"));
    let marker = tmp.join("ready");
    let lock = repo.join(".git/refs/heads/target.lock");
    sleeper(&repo.join(".git/hooks/reference-transaction"), &marker, None);
    let answer = stalled(&marker, |control| GitVcs::default().under(control).move_refs(&repo, &[movement(&repo)], None));
    assert!(marker.exists(), "reference transaction hook did not run");
    stopped(answer, Stop::Cancelled, &[], "move_refs_released_lock");
    assert!(!lock.exists());
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn move_refs_new_and_existing_packed_locks() {
    for (label, existing) in [("new", false), ("existing", true)] {
        let tmp = TempDir::new("stop-ref-packed");
        let repo = init_repo(&tmp.join("repo"));
        let marker = tmp.join("ready");
        let lock = repo.join(".git/packed-refs.lock");
        if existing { std::fs::write(&lock, "before").unwrap(); }
        sleeper(&repo.join(".git/hooks/reference-transaction"), &marker, if existing { None } else { Some(&lock) });
        let answer = stalled(&marker, |control| GitVcs::default().under(control).move_refs(&repo, &[movement(&repo)], None));
        assert!(marker.exists(), "{label}: reference transaction hook did not run");
        assert!(lock.exists(), "{label}: lock removed");
        let expected = if existing { vec![] } else { vec![lock] };
        stopped(answer, Stop::Cancelled, &expected, label);
    }
}

// Sleeping filters need sh on Unix.
#[cfg(unix)]
fn slow_filter(repo: &Path, script: &Path, marker: &Path) {
    sleeper(script, marker, None);
    git(repo, &["config", "filter.slow.clean", script.to_str().unwrap()]);
    git(repo, &["config", "filter.slow.smudge", script.to_str().unwrap()]);
    std::fs::write(repo.join(".gitattributes"), "README.md filter=slow\n").unwrap();
}

// Sleeping clean filters need sh on Unix.
#[cfg(unix)]
#[test]
fn stage_all_releases_index_lock() {
    let tmp = TempDir::new("stop-stage-filter");
    let repo = init_repo(&tmp.join("repo"));
    let marker = tmp.join("ready");
    slow_filter(&repo, &tmp.join("filter"), &marker);
    std::fs::write(repo.join("README.md"), "changed\n").unwrap();
    let answer = stalled(&marker, |control| GitVcs::default().under(control).stage_all(&repo));
    assert!(marker.exists(), "clean filter did not run");
    stopped(answer, Stop::Cancelled, &[], "stage_all_releases_index_lock");
    assert!(!repo.join(".git/index.lock").exists());
}

// Sleeping filters need sh on Unix.
#[cfg(unix)]
fn slow_filter_holding_index(repo: &Path, script: &Path, marker: &Path) {
    use crate::git_vcs_process_cap::shell_quote;
    slow_filter(repo, script, marker);
    hook(script, &format!("test -f {} || exit 1\ntouch {}\nsleep 300",
        shell_quote(&repo.join(".git/index.lock")), shell_quote(marker)));
}

// Sleeping clean filters need sh on Unix.
#[cfg(unix)]
#[test]
fn track_paths_with_kinds_releases_index_lock() {
    use ccvcslib::RevisionEntryKind;
    let tmp = TempDir::new("stop-track-filter");
    let repo = init_repo(&tmp.join("repo"));
    let marker = tmp.join("ready");
    slow_filter_holding_index(&repo, &tmp.join("filter"), &marker);
    std::fs::write(repo.join("README.md"), "changed\n").unwrap();
    let answer = stalled(&marker, |control| GitVcs::default().under(control)
        .track_paths_with_kinds(&repo, &[("README.md".into(), RevisionEntryKind::ExecutableFile)]));
    assert!(marker.exists(), "clean filter did not run");
    stopped(answer, Stop::Cancelled, &[], "track_paths_with_kinds_releases_index_lock");
    assert!(!repo.join(".git/index.lock").exists());
}

// Sleeping smudge filters need sh on Unix.
#[cfg(unix)]
#[test]
fn write_paths_from_releases_index_lock() {
    let tmp = TempDir::new("stop-write-filter");
    let repo = init_repo(&tmp.join("repo"));
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let marker = tmp.join("ready");
    slow_filter_holding_index(&repo, &tmp.join("filter"), &marker);
    std::fs::write(repo.join("README.md"), "changed\n").unwrap();
    let answer = stalled(&marker, |control| GitVcs::default().under(control)
        .write_paths_from(&repo, &tree, &["README.md".into()]));
    assert!(marker.exists(), "smudge filter did not run");
    stopped(answer, Stop::Cancelled, &[], "write_paths_from_releases_index_lock");
    assert!(!repo.join(".git/index.lock").exists());
}

#[cfg(unix)]
#[test]
fn sparse_off_names_index_and_config_locks_linked_worktree() {
    use crate::git_vcs_process_cap::shell_quote;
    let tmp = TempDir::new("stop-index-hook");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::create_dir_all(repo.join("d")).unwrap();
    std::fs::create_dir_all(repo.join("e")).unwrap();
    std::fs::write(repo.join("d/file"), "d\n").unwrap();
    std::fs::write(repo.join("e/file"), "e\n").unwrap();
    commit_all(&repo, "files");
    let dir = tmp.join("linked");
    crate::test_repo::add_worktree(&repo, &dir);
    git(&dir, &["sparse-checkout", "set", "--cone", "d"]);
    let marker = tmp.join("ready");
    let lock = repo.join(".git/worktrees/linked/index.lock");
    let config = repo.join(".git/config.lock");
    let worktree_config = repo.join(".git/worktrees/linked/config.worktree.lock");
    hook(&repo.join(".git/hooks/post-index-change"), &format!(
        "touch {} {} {}\ntouch {}\nsleep 300", shell_quote(&lock), shell_quote(&config),
        shell_quote(&worktree_config), shell_quote(&marker)));
    let answer = stalled(&marker, |control| GitVcs::default().under(control).sparse_off(&dir));
    assert!(marker.exists(), "post-index-change did not run for sparse_off");
    assert!(lock.exists(), "hook lock missing for sparse_off");
    stopped(answer, Stop::Cancelled, &[lock, config, worktree_config], "sparse_off linked");
}

#[cfg(unix)]
#[test]
fn sparse_off_repeat_after_stopped_fill_writes_every_file() {
    use crate::git_vcs_process_cap::shell_quote;

    let tmp = TempDir::new("sparse-off-stopped-fill");
    let repo = init_repo(&tmp.join("repo"));
    let files: &[(&str, &[u8])] = &[
        ("README.md", b"# fixture\n"),
        ("src/deep/sub/leaf.ts", b"export const leaf = 1;\n"),
        ("d/file", b"d contents\n"),
        ("d/other", b"other contents\n"),
        ("e/file", b"e contents\n"),
    ];
    for (path, bytes) in &files[2..] {
        std::fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        std::fs::write(repo.join(path), bytes).unwrap();
    }
    let revision = Revision(commit_all(&repo, "files"));
    let copy = tmp.join("empty");
    GitVcs::default().make_empty_working_copy(&repo, &copy, &revision, None).unwrap();
    let admin = git_out(&copy, &["rev-parse", "--absolute-git-dir"]);
    let admin = Path::new(&admin);
    assert!(!admin.join("index").exists());

    let marker = tmp.join("ready");
    let first = tmp.join("first");
    let hook_path = repo.join(".git/hooks/post-index-change");
    hook(&hook_path, &format!("if [ ! -e {} ]; then\n    touch {}\n    touch {}\n    sleep 300\nfi",
        shell_quote(&first), shell_quote(&first), shell_quote(&marker)));
    let answer = stalled(&marker, |control| GitVcs::default().under(control).sparse_off(&copy));
    assert!(marker.exists(), "post-index-change did not run");
    stopped(answer, Stop::Cancelled, &[], "sparse_off stopped fill");
    assert!(!admin.join("index").exists());

    std::fs::remove_file(hook_path).unwrap();
    assert_eq!(GitVcs::default().sparse_off(&copy), Ok(()));
    for (path, bytes) in files {
        assert_eq!(std::fs::read(copy.join(path)).ok().as_deref(), Some(*bytes), "{path}");
    }
    git(&copy, &["diff-index", "--cached", "--quiet", "HEAD"]);
    let tags = git_out(&copy, &["ls-files", "-t"]);
    assert!(!tags.lines().any(|line| line.starts_with("S ")), "{tags}");
}

// Windows ends the job before git can clean up.
#[cfg(windows)]
#[test]
fn stage_all_windows_names_index_lock() {
    let tmp = TempDir::new("stop-stage-windows");
    let repo = init_repo(&tmp.join("repo"));
    let marker = tmp.join("ready");
    let filter = tmp.join("filter.sh");
    std::fs::write(&filter, format!("#!/bin/sh\ntouch '{}'\nsleep 300\n", marker.to_string_lossy().replace('\\', "/"))).unwrap();
    git(&repo, &["config", "filter.slow.clean", &format!("sh '{}'", filter.to_string_lossy().replace('\\', "/"))]);
    std::fs::write(repo.join(".gitattributes"), "README.md filter=slow\n").unwrap();
    std::fs::write(repo.join("README.md"), "changed\n").unwrap();
    let lock = repo.join(".git/index.lock");
    let answer = stalled(&marker, |control| GitVcs::default().under(control).stage_all(&repo));
    assert!(marker.exists(), "clean filter did not run");
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "stage_all_windows_names_index_lock");
}

// Windows ends the job before git can clean up. Git runs the reference-transaction hook in its "preparing" state
// before it takes its ref locks (move_refs_released_lock shows the hook waiting there leaves none), so the hook
// creates the ref lock itself, as the unix siblings' sleeper does, before it signals ready.
#[cfg(windows)]
#[test]
fn move_refs_windows_names_git_lock() {
    let tmp = TempDir::new("stop-ref-windows");
    let repo = init_repo(&tmp.join("repo"));
    let marker = tmp.join("ready");
    let lock = repo.join(".git/refs/heads/target.lock");
    let slashed = |path: &Path| path.to_string_lossy().replace('\\', "/");
    std::fs::write(repo.join(".git/hooks/reference-transaction"),
        format!("#!/bin/sh\ntouch '{}'\ntouch '{}'\nsleep 300\n", slashed(&lock), slashed(&marker))).unwrap();
    let movement = RefMove { name: "refs/heads/target".into(), expected: Expected::MustNotExist,
        new: Some(Revision(git_out(&repo, &["rev-parse", "HEAD"]))) };
    let answer = stalled(&marker, |control| GitVcs::default().under(control).move_refs(&repo, &[movement], None));
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "move_refs_windows_names_git_lock");
}
