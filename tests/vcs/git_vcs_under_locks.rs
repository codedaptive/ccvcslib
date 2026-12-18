// codechi:test zut
//! Stopped writes report only new locks belonging to the interrupted git run.

use ccvcslib::{CallControl, CancelHandle, Expected, GitVcs, RefMove, Revision, Stop, Vcs, VcsError};
#[cfg(unix)]
use ccvcslib::{PushCheck, RefPush};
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

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn move_refs_linked_worktree_uses_common_dir() {
    let tmp = TempDir::new("stop-ref-worktree");
    let repo = init_repo(&tmp.join("repo"));
    let worktree = tmp.join("linked");
    crate::test_repo::add_worktree(&repo, &worktree);
    let lock = repo.join(".git/packed-refs.lock");
    let marker = tmp.join("ready");
    sleeper(&repo.join(".git/hooks/reference-transaction"), &marker, Some(&lock));
    let answer = stalled(&marker, |control| GitVcs::default().under(control).move_refs(&worktree, &[movement(&worktree)], None));
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "move_refs_linked_worktree_uses_common_dir");
}

// Sleeping hooks need sh on Unix. Git invokes reference-transaction for symbolic-ref too.
#[cfg(unix)]
#[test]
fn put_on_branch_linked_worktree_uses_common_dir() {
    let tmp = TempDir::new("stop-head-worktree");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "destination"]);
    let worktree = tmp.join("linked");
    crate::test_repo::add_worktree(&repo, &worktree);
    let lock = repo.join(".git/packed-refs.lock");
    let marker = tmp.join("ready");
    sleeper(&repo.join(".git/hooks/reference-transaction"), &marker, Some(&lock));
    let answer = stalled(&marker, |control| GitVcs::default().under(control).put_on_branch(&worktree, "refs/heads/destination", None));
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "put_on_branch_linked_worktree_uses_common_dir");
}

#[cfg(unix)]
fn remote(tmp: &TempDir) -> std::path::PathBuf {
    let repo = init_repo(&tmp.join("repo"));
    let bare = tmp.join("remote.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    crate::test_repo::own_config(&bare);
    git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    repo
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn fetch_ref_names_new_packed_lock() {
    let tmp = TempDir::new("stop-fetch-lock");
    let repo = remote(&tmp);
    git(&repo, &["push", "-q", "origin", "HEAD:refs/heads/source"]);
    let marker = tmp.join("ready");
    let lock = repo.join(".git/packed-refs.lock");
    sleeper(&repo.join(".git/hooks/reference-transaction"), &marker, Some(&lock));
    let answer = stalled(&marker, |control| GitVcs::default().under(control).fetch_ref(&repo, "origin", "refs/heads/source", "refs/heads/fetched"));
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "fetch_ref_names_new_packed_lock");
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
fn push_setup(tmp: &TempDir) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf, RefPush) {
    let repo = remote(tmp);
    let marker = tmp.join("ready");
    let lock = repo.join(".git/refs/remotes/origin/target.lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    sleeper(&repo.join(".git/hooks/pre-push"), &marker, Some(&lock));
    let push = RefPush { local: Some(Revision(git_out(&repo, &["rev-parse", "HEAD"]))),
        remote_ref: "refs/heads/target".into(), check: PushCheck::MustNotExist };
    (repo, marker, lock, push)
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn push_refs_names_tracking_lock() {
    let tmp = TempDir::new("stop-push-lock");
    let (repo, marker, lock, push) = push_setup(&tmp);
    let answer = stalled(&marker, |control| GitVcs::default().under(control).push_refs(&repo, "origin", &[push], None));
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "push_refs_names_tracking_lock");
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn push_refs_atomic_names_tracking_lock() {
    let tmp = TempDir::new("stop-atomic-lock");
    let (repo, marker, lock, push) = push_setup(&tmp);
    let answer = stalled(&marker, |control| GitVcs::default().under(control).push_refs_atomic(&repo, "origin", &[push], None));
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "push_refs_atomic_names_tracking_lock");
}

#[cfg(unix)]
#[test]
fn push_refs_with_messages_names_tracking_lock() {
    let tmp = TempDir::new("stop-push_refs_with_messages");
    let (repo, marker, lock, push) = push_setup(&tmp);
    let answer = stalled(&marker, |control| {
        GitVcs::default().under(control).push_refs_with_messages(&repo, "origin", &[push], None)
    });
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "push_refs_with_messages_names_tracking_lock");
}

#[cfg(unix)]
#[test]
fn push_refs_atomic_with_messages_names_tracking_lock() {
    let tmp = TempDir::new("stop-push_refs_atomic_with_messages");
    let (repo, marker, lock, push) = push_setup(&tmp);
    let answer = stalled(&marker, |control| {
        GitVcs::default().under(control).push_refs_atomic_with_messages(&repo, "origin", &[push], None)
    });
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[lock], "push_refs_atomic_with_messages_names_tracking_lock");
}

// Sleeping clean filters need sh on Unix.
#[cfg(unix)]
#[test]
fn files_as_tree_does_not_name_caller_locks() {
    let tmp = TempDir::new("stop-tree-filter");
    let repo = init_repo(&tmp.join("repo"));
    let marker = tmp.join("ready");
    let lock = repo.join(".git/packed-refs.lock");
    let filter = tmp.join("filter");
    sleeper(&filter, &marker, Some(&lock));
    git(&repo, &["config", "filter.slow.clean", filter.to_str().unwrap()]);
    std::fs::write(repo.join(".gitattributes"), "README.md filter=slow\n").unwrap();
    std::fs::write(repo.join("README.md"), "changed\n").unwrap();
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let answer = stalled(&marker, |control| GitVcs::default().under(control).files_as_tree(&repo, &base, &[]));
    assert!(marker.exists());
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[], "files_as_tree_does_not_name_caller_locks");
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

// An existing index.lock makes git refuse an index write before it can be stopped mid-write.
// The existing row of make_empty_working_copy_names_new_locks_and_keeps_existing and the
// "present before, stopped" row of src/locks_left_after_tests.rs's
// unit_locks_left_after_names_new_locks_of_a_stopped_run cover a pre-existing lock kept and not named.
// The post-index-change hook runs after git releases the index lock.
#[cfg(unix)]
fn index_hook_case(kind: &str, linked: bool) {
    use ccvcslib::RevisionEntryKind;
    let tmp = TempDir::new("stop-index-hook");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::create_dir_all(repo.join("d")).unwrap();
    std::fs::create_dir_all(repo.join("e")).unwrap();
    std::fs::write(repo.join("d/file"), "d\n").unwrap();
    std::fs::write(repo.join("e/file"), "e\n").unwrap();
    let head = Revision(commit_all(&repo, "files"));
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let dir = if linked {
        let worktree = tmp.join("linked");
        crate::test_repo::add_worktree(&repo, &worktree);
        worktree
    } else { repo.clone() };
    if kind == "add_paths" || kind == "sparse_off" { git(&dir, &["sparse-checkout", "set", "--cone", "d"]); }
    if kind.starts_with("track") { std::fs::write(dir.join("new"), "new\n").unwrap(); }
    let target = if kind == "move_read_tree" {
        std::fs::write(dir.join("README.md"), "target\n").unwrap();
        commit_all(&dir, "target");
        let target = Revision(git_out(&dir, &["rev-parse", "HEAD^{tree}"]));
        git(&dir, &["reset", "--hard", &head.0]);
        std::fs::File::open(dir.join("README.md")).unwrap().set_times(
            std::fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH + Duration::from_secs(4_070_908_800)),
        ).unwrap();
        target
    } else { tree.clone() };
    let marker = tmp.join("ready");
    let lock = if linked { repo.join(".git/worktrees/linked/index.lock") } else { repo.join(".git/index.lock") };
    if kind == "sparse_off" {
        use crate::git_vcs_process_cap::shell_quote;
        let config = repo.join(".git/config.lock");
        let worktree_config = if linked { repo.join(".git/worktrees/linked/config.worktree.lock") }
            else { repo.join(".git/config.worktree.lock") };
        hook(&repo.join(".git/hooks/post-index-change"), &format!(
            "touch {} {} {}\ntouch {}\nsleep 300", shell_quote(&lock), shell_quote(&config),
            shell_quote(&worktree_config), shell_quote(&marker)));
    } else if kind == "track_index_info" || kind == "move_read_tree" || kind == "fill_checkout_index" {
        use crate::git_vcs_process_cap::shell_quote;
        let gate = if kind == "track_index_info" || kind == "fill_checkout_index" {
            format!("if [ ! -e {} ]; then touch {}; exit 0; fi", shell_quote(&tmp.join("first")), shell_quote(&tmp.join("first")))
        } else {
            format!("if ! grep -q '^target$' {}; then exit 0; fi", shell_quote(&dir.join("README.md")))
        };
        hook(&repo.join(".git/hooks/post-index-change"), &format!(
            "{gate}\ntouch {}\ntouch {}\nsleep 300", shell_quote(&lock), shell_quote(&marker)));
    } else {
        sleeper(&repo.join(".git/hooks/post-index-change"), &marker, Some(&lock));
    }
    let answer = stalled(&marker, |control| {
        let vcs = GitVcs::default().under(control);
        match kind {
            "set_index" => vcs.set_index(&dir, &tree),
            "add_paths" => vcs.add_paths(&dir, &["e".into()]),
            "sparse_off" => vcs.sparse_off(&dir),
            "choose_paths" => vcs.choose_paths(&dir, &["d".into()]),
            "track" | "track_index_info" => vcs.track_paths_with_kinds(&dir, &[("new".into(), RevisionEntryKind::ExecutableFile)]),
            "nested" => vcs.record_nested_repository(&dir, "nested", &head),
            "move" | "move_read_tree" => vcs.move_working_copy(&dir, &tree, &target).map(drop),
            "fill" | "fill_checkout_index" => vcs.fill_working_copy(&dir),
            "write" => vcs.write_paths_from(&dir, &tree, &["README.md".into()]),
            _ => unreachable!(),
        }
    });
    assert!(marker.exists(), "post-index-change did not run for {kind}");
    assert!(lock.exists(), "hook lock missing for {kind}");
    let label = format!("{kind}{}", if linked { " linked" } else { "" });
    if kind == "sparse_off" {
        let worktree_config = if linked { repo.join(".git/worktrees/linked/config.worktree.lock") }
            else { repo.join(".git/config.worktree.lock") };
        stopped(answer, Stop::Cancelled, &[lock, repo.join(".git/config.lock"), worktree_config], &label);
    } else {
        stopped(answer, Stop::Cancelled, &[lock], &label);
    }
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
macro_rules! index_hook_tests {
    ($( $name:ident => $kind:literal ),* $(,)?) => { $(
        #[test]
        fn $name() { index_hook_case($kind, false); }
    )* };
}

#[cfg(unix)]
index_hook_tests! {
    set_index_names_index_lock => "set_index",
    add_paths_names_index_lock => "add_paths",
    sparse_off_names_index_and_config_locks => "sparse_off",
    choose_paths_names_index_lock => "choose_paths",
    record_nested_repository_names_index_lock => "nested",
    write_paths_from_names_index_lock => "write",
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn fill_working_copy_names_index_lock() {
    for row in ["fill", "fill_checkout_index"] { index_hook_case(row, false); }
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn track_paths_with_kinds_names_index_lock() {
    for row in ["track", "track_index_info"] { index_hook_case(row, false); }
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn move_working_copy_names_index_lock() {
    for row in ["move", "move_read_tree"] { index_hook_case(row, false); }
}

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn set_index_linked_worktree_names_own_index_lock() { index_hook_case("set_index", true); }

#[cfg(unix)]
#[test]
fn sparse_off_names_index_and_config_locks_linked_worktree() { index_hook_case("sparse_off", true); }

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

// Sleeping hooks need sh on Unix.
#[cfg(unix)]
#[test]
fn make_empty_working_copy_names_new_locks_and_keeps_existing() {
    use crate::git_vcs_process_cap::shell_quote;
    for (name, existing) in [("branch", false), ("existing", true)] {
        let tmp = TempDir::new("stop-worktree-ref");
        let repo = init_repo(&tmp.join("repo"));
        let into = tmp.join(name);
        let marker = tmp.join("ready");
        let packed = repo.join(".git/packed-refs.lock");
        if existing { std::fs::write(&packed, "before").unwrap(); }
        let lock = repo.join(".git/refs/heads/b.lock");
        let create = if existing { String::new() } else { format!("touch {}\n", shell_quote(&lock)) };
        hook(&repo.join(".git/hooks/reference-transaction"), &format!("input=$(cat)\nif [ \"$1\" = committed ] && printf '%s\\n' \"$input\" | grep -q ' refs/heads/b$'; then\n{create}touch {}\nsleep 300\nfi", shell_quote(&marker)));
        let revision = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
        let answer = stalled(&marker, |control| GitVcs::default().under(control).make_empty_working_copy(&repo, &into, &revision, Some("refs/heads/b")));
        assert!(marker.exists(), "reference-transaction did not run for {name}");
        if existing { assert!(packed.exists(), "{name}: packed-refs.lock removed"); stopped(answer, Stop::Cancelled, &[], name); }
        else { assert!(lock.exists(), "{name}: ref lock missing"); stopped(answer, Stop::Cancelled, &[lock], name); }
    }
}

// Sleeping hooks need sh on Unix. The hook stalls in a prepared ref-deletion transaction of the prune, after git
// released packed-refs.lock, so the hook creates the lock itself.
#[cfg(unix)]
#[test]
fn pack_store_names_packed_refs_lock() {
    use crate::git_vcs_process_cap::shell_quote;
    let tmp = TempDir::new("stop-pack-store");
    let repo = tmp.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    crate::test_repo::own_config(&repo);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "init"]);
    git(&repo, &["branch", "side"]);
    let marker = tmp.join("ready");
    let lock = repo.join(".git/packed-refs.lock");
    let log = tmp.join("hook-log");
    hook(&repo.join(".git/hooks/reference-transaction"), &format!(
        "input=$(cat)\nprintf '%s %s\\n' \"$1\" \"$input\" >> {}\n[ \"$1\" = prepared ] || exit 0\nprintf '%s\\n' \"$input\" | while read -r old new ref; do\n    case $old in *[!0]*) ;; *) continue ;; esac\n    case $new in *[!0]*) continue ;; esac\n    touch {}\n    touch {}\n    sleep 300\ndone",
        shell_quote(&log), shell_quote(&lock), shell_quote(&marker)));
    let answer = stalled(&marker, |control| GitVcs::default().under(control).pack_store(&repo));
    assert!(marker.exists(), "prune reference-transaction hook did not run: {answer:?}; hook log: {}; packed: {:?}; loose side: {}; hook: {:?}",
        std::fs::read_to_string(&log).unwrap_or_default(),
        std::fs::read_to_string(repo.join(".git/packed-refs")).ok(),
        repo.join(".git/refs/heads/side").exists(),
        std::fs::read_to_string(repo.join(".git/hooks/reference-transaction")).ok());
    assert!(lock.exists(), "hook lock missing");
    stopped(answer, Stop::Cancelled, &[repo.join(".git/packed-refs.lock")], "pack_store_names_packed_refs_lock");
}

// No row stalls a detached make_empty_working_copy: at every stall found git still held worktrees/<name>/HEAD.lock
// and removed it on stop; lock_refs in src/git_make_empty_working_copy.rs names it.
// set_index on a full copy has a stall here only through post-index-change.
// commit_tree disables signing and write_blob runs no hook, filter or merge driver. index_as_tree and tree_of_entries
// write a temporary index, where a post-index-change hook can run; it is not the caller's, so they name no lock.
// tree_with_paths uses stored entries and a private index, not clean filters.
// Re-init disables hooks and has no external program to stall while config.lock is held.
// commit_index disables hooks.

#[cfg(unix)]
fn conflicting_history(repo: &Path) -> (Revision, Revision, Revision) {
    std::fs::write(repo.join(".gitattributes"), "conflict merge=slow\n").unwrap();
    std::fs::write(repo.join("conflict"), "base\n").unwrap();
    let base = Revision(commit_all(repo, "base"));
    git(repo, &["checkout", "-qb", "topic"]);
    std::fs::write(repo.join("conflict"), "topic\n").unwrap();
    let topic = Revision(commit_all(repo, "topic"));
    git(repo, &["checkout", "-qb", "destination", &base.0]);
    std::fs::write(repo.join("conflict"), "destination\n").unwrap();
    let destination = Revision(commit_all(repo, "destination"));
    (base, topic, destination)
}

// Sleeping merge drivers need sh on Unix.
#[cfg(unix)]
#[test]
fn merge_trees_stopped_without_locks() {
    let tmp = TempDir::new("stop-merge-driver");
    let repo = init_repo(&tmp.join("repo"));
    let (base, topic, destination) = conflicting_history(&repo);
    let marker = tmp.join("ready");
    let lock = repo.join(".git/packed-refs.lock");
    let driver = tmp.join("driver");
    sleeper(&driver, &marker, Some(&lock));
    git(&repo, &["config", "merge.slow.driver", driver.to_str().unwrap()]);
    let answer = stalled(&marker, |control| GitVcs::default().under(control)
        .merge_trees(&repo, &destination, &topic, None, &base));
    assert!(marker.exists(), "merge driver did not run");
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[], "merge_trees_stopped_without_locks");
}

// Sleeping merge drivers need sh on Unix.
#[cfg(unix)]
#[test]
fn replay_onto_stopped_without_locks() {
    let tmp = TempDir::new("stop-replay-driver");
    let repo = init_repo(&tmp.join("repo"));
    let (base, _topic, destination) = conflicting_history(&repo);
    let marker = tmp.join("ready");
    let lock = repo.join(".git/packed-refs.lock");
    let driver = tmp.join("driver");
    sleeper(&driver, &marker, Some(&lock));
    git(&repo, &["config", "merge.slow.driver", driver.to_str().unwrap()]);
    let answer = stalled(&marker, |control| GitVcs::default().under(control)
        .replay_onto(&repo, &base, "refs/heads/topic", &destination, &base));
    assert!(marker.exists(), "replay merge driver did not run");
    assert!(lock.exists());
    stopped(answer, Stop::Cancelled, &[], "replay_onto_stopped_without_locks");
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
