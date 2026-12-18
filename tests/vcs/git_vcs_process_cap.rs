// codechi:test zit
//! The cross-process git cap, hook reentrancy, and the system version against real git.
//! Cap tests use Unix shell hooks and filters, so they run only on Unix.

use ccvcslib::{GitVcs, SystemVersion, Vcs};
use crate::test_repo::{init_repo, TempDir};

#[cfg(unix)]
use ccvcslib::{GitEnvPolicy, Revision};
#[cfg(unix)]
use crate::git_fixture::git_out;
#[cfg(unix)]
use crate::test_repo::git;
#[cfg(unix)]
use std::fs::{self, File, OpenOptions, TryLockError};
#[cfg(unix)]
use std::os::unix::fs::{symlink, MetadataExt, OpenOptionsExt, PermissionsExt};
#[cfg(unix)]
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::{Child, Command, ExitStatus};
#[cfg(unix)]
use std::time::{Duration, Instant};

#[cfg(unix)]
const CHILD_TEST: &str = "git_vcs_process_cap::cap_child";
#[cfg(unix)]
const DEADLINE: Duration = Duration::from_secs(120);

#[cfg(unix)]
pub(crate) fn slots(tmp: &Path) -> PathBuf {
    let uid = fs::metadata(tmp).unwrap().uid();
    tmp.join(format!("ccvcslib-git-slots-{uid}"))
}

#[cfg(unix)]
pub(crate) fn slot_count() -> usize {
    std::thread::available_parallelism().map_or(8, |n| n.get().min(8))
}

// Owner-only, as the library makes them: a slot file open to others is not the user's own (spec 6.5) and would send
// the call to the in-process limit instead of waiting on it.
#[cfg(unix)]
pub(crate) fn hold_slots(dir: &Path, count: usize) -> Vec<File> {
    (0..count).map(|n| {
        let file = OpenOptions::new().read(true).write(true).create(true).mode(0o600)
            .truncate(false).open(dir.join(format!("slot-{n}"))).unwrap();
        file.try_lock().unwrap();
        file
    }).collect()
}

#[cfg(unix)]
pub(crate) fn write_hook(repo: &Path, script: &str) {
    let hook = repo.join(".git/hooks/pre-commit");
    fs::write(&hook, script).unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
pub(crate) fn shell_quote(path: &Path) -> String {
    format!("'{}'", path.to_str().unwrap().replace('\'', "'\\''"))
}

#[cfg(unix)]
pub(crate) fn spawn_child(tmp: &TempDir, repo: &Path, mode: &str) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD_TEST, "--include-ignored", "--nocapture", "--test-threads=1"])
        .env("CCVCSLIB_CAP_CHILD", mode)
        .env("CCVCSLIB_CAP_REPO", repo)
        .env("TMPDIR", &tmp.path)
        .env_remove("CCVCSLIB_GIT_SLOT")
        .spawn().unwrap()
}

#[cfg(unix)]
pub(crate) fn wait_child(child: &mut Child) -> ExitStatus {
    let until = Instant::now() + DEADLINE;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if Instant::now() >= until {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("child timed out waiting for a git slot or hook deadlocked");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

// A failed assertion must not leave the other test children running.
#[cfg(unix)]
pub(crate) struct Children(pub(crate) Vec<Child>);

#[cfg(unix)]
impl Drop for Children {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(unix)]
#[test]
#[ignore = "invoked by the process-cap tests in an isolated child"]
fn cap_child() {
    let Ok(mode) = std::env::var("CCVCSLIB_CAP_CHILD") else { return };
    let repo = PathBuf::from(std::env::var_os("CCVCSLIB_CAP_REPO").unwrap());
    match mode.as_str() {
        "deadline-wait" => {
            let answer = GitVcs::default().under(ccvcslib::CallControl::default().deadline(Duration::from_millis(500)))
                .revision(&repo);
            assert!(matches!(answer, Err(ccvcslib::VcsError::Stopped { stop: ccvcslib::Stop::DeadlinePassed, .. })), "{answer:?}");
        }
        "deadline-commit" => {
            let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
            let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
            // The parent picks the deadline and writes it beside the repository, in milliseconds.
            let millis = fs::read_to_string(repo.parent().unwrap().join("deadline-ms")).unwrap().parse().unwrap();
            let answer = GitVcs::default().under(ccvcslib::CallControl::default().deadline(Duration::from_millis(millis)))
                .commit_with_hooks(&repo, &tree, &[head], "m", None, None);
            assert!(matches!(answer, Err(ccvcslib::VcsError::Stopped { stop: ccvcslib::Stop::DeadlinePassed, .. })), "{answer:?}");
            let folder = slots(repo.parent().unwrap());
            for n in 0..slot_count() {
                // A slot not yet made is free; create it so the same lock check covers every slot.
                let file = OpenOptions::new().read(true).write(true).create(true).mode(0o600)
                    .truncate(false).open(folder.join(format!("slot-{n}"))).unwrap();
                assert!(file.try_lock().is_ok(), "slot-{n} is still held");
            }
        }
        "revision" => { GitVcs::default().revision(&repo).unwrap(); }
        "stage" => { GitVcs::default().stage_all(&repo).unwrap(); }
        "stages" => {
            let count: usize = fs::read_to_string(repo.join("count")).unwrap().parse().unwrap();
            std::thread::scope(|scope| {
                for k in 0..count {
                    let repo = repo.join(format!("repo-{k}"));
                    scope.spawn(move || GitVcs::default().stage_all(&repo).unwrap());
                }
            });
        }
        "commit" => {
            let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
            let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
            GitVcs::default().commit_with_hooks(&repo, &tree, &[head], "m", None, None).unwrap();
        }
        "hook" => {
            let answer = GitVcs { policy: GitEnvPolicy::Hook }.revision(&repo).unwrap();
            fs::write(std::env::var_os("CCVCSLIB_CAP_ANSWER").unwrap(), answer.0).unwrap();
        }
        _ => panic!("unknown child operation: {mode}"),
    }
}

#[cfg(unix)]
#[test]
fn the_slot_folder_is_made_owner_only_under_the_uid_name() {
    let tmp = TempDir::new("cap-folder");
    let repo = init_repo(&tmp.join("repo"));
    let mut children = Children(vec![spawn_child(&tmp, &repo, "revision")]);
    assert!(wait_child(&mut children.0[0]).success(), "revision child failed");
    let metadata = fs::symlink_metadata(slots(&tmp.path)).unwrap();
    assert!(metadata.file_type().is_dir());
    assert_eq!(metadata.mode() & 0o777, 0o700);
    assert_eq!(metadata.uid(), fs::metadata(&tmp.path).unwrap().uid());
}

#[cfg(unix)]
#[test]
fn an_unusable_slot_folder_runs_the_call_in_the_in_process_limit() {
    for kind in ["open to others", "a link"] {
        let tmp = TempDir::new("cap-unusable");
        let repo = init_repo(&tmp.join("repo"));
        let folder = slots(&tmp.path);
        let actual = if kind == "a link" { tmp.join("actual") } else { folder.clone() };
        fs::create_dir(&actual).unwrap();
        fs::set_permissions(&actual, fs::Permissions::from_mode(if kind == "a link" { 0o700 } else { 0o777 })).unwrap();
        let _held = hold_slots(&actual, 8);
        if kind == "a link" { symlink(&actual, &folder).unwrap(); }
        let mut children = Children(vec![spawn_child(&tmp, &repo, "revision")]);
        assert!(wait_child(&mut children.0[0]).success(), "{kind}: revision child failed");
    }
}

#[cfg(unix)]
#[test]
fn an_unusable_slot_file_runs_the_call_in_the_in_process_limit() {
    let rows = ["dangling link", "hard link", "FIFO", "group bit"];
    let results = std::thread::scope(|scope| {
        let jobs: Vec<_> = rows.into_iter().map(|kind| (kind, scope.spawn(move || {
            let tmp = TempDir::new("cap-bad-slot");
            let repo = init_repo(&tmp.join("repo"));
            let folder = slots(&tmp.path);
            fs::create_dir(&folder).unwrap();
            fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
            let mut held = Vec::new();
            if kind == "hard link" {
                let real = folder.join("real");
                let file = File::create(&real).unwrap();
                fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
                file.try_lock().unwrap();
                held.push(file);
            }
            for n in 0..8 {
                let slot = folder.join(format!("slot-{n}"));
                match kind {
                    "dangling link" => symlink(tmp.join(&format!("target-{n}")), &slot).unwrap(),
                    "hard link" => fs::hard_link(folder.join("real"), &slot).unwrap(),
                    // This row proves that opening a FIFO slot does not block the call (a hang fails it by the
                    // deadline). That a FIFO is refused as a slot is proven by the "not a regular file" row in
                    // src/is_private_slot_file_tests.rs: macOS refuses flock on a FIFO, so here it cannot show it.
                    "FIFO" => {
                        assert!(Command::new("mkfifo").args(["-m", "600"]).arg(&slot).status().unwrap().success());
                        fs::set_permissions(&slot, fs::Permissions::from_mode(0o600)).unwrap();
                        let file = OpenOptions::new().read(true).write(true).open(&slot).unwrap();
                        if let Err(error) = file.try_lock() {
                            eprintln!("FIFO slot-{n}: lock unavailable: {error:?}");
                        }
                        held.push(file);
                    }
                    "group bit" => {
                        let file = File::create(&slot).unwrap();
                        fs::set_permissions(&slot, fs::Permissions::from_mode(0o640)).unwrap();
                        file.try_lock().unwrap();
                        held.push(file);
                    }
                    _ => unreachable!(),
                }
            }
            let mut children = Children(vec![spawn_child(&tmp, &repo, "revision")]);
            assert!(wait_child(&mut children.0[0]).success(), "{kind}: revision child failed");
            if kind == "dangling link" {
                for n in 0..8 {
                    assert!(!tmp.join(&format!("target-{n}")).exists(), "{kind}: target-{n} was created");
                }
            }
            drop(held);
        }))).collect();
        jobs.into_iter().map(|(kind, job)| (kind, job.join())).collect::<Vec<_>>()
    });
    let mut failed = Vec::new();
    for (kind, result) in results {
        if result.is_err() {
            eprintln!("{kind}: FAILED");
            failed.push(kind);
        } else {
            eprintln!("{kind}: passed");
        }
    }
    assert!(failed.is_empty(), "unusable slot file rows failed: {failed:?}");
}

#[cfg(unix)]
#[test]
fn the_cap_holds_at_n_across_processes() {
    let tmp = TempDir::new("cap-across-processes");
    let n = slot_count();
    let total = n + 2;
    let mut children = Children(Vec::new());
    for k in 0..total {
        let repo = init_repo(&tmp.join(&format!("repo-{k}")));
        let started = tmp.join(&format!("started-{k}"));
        let release = tmp.join("release");
        let filter = tmp.join(&format!("filter-{k}"));
        fs::write(&filter, format!("#!/bin/sh\ntouch {}\ni=0\nwhile [ ! -e {} ]; do\n  [ \"$i\" -lt 1200 ] || exit 1\n  i=$((i + 1))\n  sleep 0.1\ndone\ncat\n", shell_quote(&started), shell_quote(&release))).unwrap();
        fs::set_permissions(&filter, fs::Permissions::from_mode(0o755)).unwrap();
        git(&repo, &["config", "filter.wait.clean", &shell_quote(&filter)]);
        fs::write(repo.join(".gitattributes"), "*.wait filter=wait\n").unwrap();
        fs::write(repo.join("x.wait"), "content\n").unwrap();
        children.0.push(spawn_child(&tmp, &repo, "stage"));
    }
    let count_started = || (0..total).filter(|k| tmp.join(&format!("started-{k}")).exists()).count();
    let until = Instant::now() + DEADLINE;
    while count_started() < n {
        assert!(Instant::now() < until, "timed out waiting for git slots or clean filters");
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(count_started(), n, "more than N git processes reached their filters");
    for k in 0..n {
        let file = OpenOptions::new().read(true).write(true).open(slots(&tmp.path).join(format!("slot-{k}"))).unwrap();
        assert!(matches!(file.try_lock(), Err(TryLockError::WouldBlock)), "slot-{k} is not held");
    }
    fs::write(tmp.join("release"), "release").unwrap();
    for child in &mut children.0 {
        assert!(wait_child(child).success(), "stage child failed");
    }
    assert_eq!(count_started(), total);
}

#[cfg(unix)]
#[test]
fn a_hook_inside_a_write_asks_a_question_without_waiting() {
    let tmp = TempDir::new("cap-hook");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["config", "user.name", "t"]);
    git(&repo, &["config", "user.email", "t@t"]);
    let folder = slots(&tmp.path);
    fs::create_dir(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    let _held = hold_slots(&folder, slot_count() - 1);
    let answer = tmp.join("answer");
    let exe = std::env::current_exe().unwrap();
    write_hook(&repo, &format!("#!/bin/sh\nCCVCSLIB_CAP_CHILD=hook CCVCSLIB_CAP_ANSWER={} {} --exact {} --include-ignored --nocapture --test-threads=1\n", shell_quote(&answer), shell_quote(&exe), CHILD_TEST));
    git(&repo, &["config", "core.hooksPath", ".git/hooks"]);
    let mut children = Children(vec![spawn_child(&tmp, &repo, "commit")]);
    assert!(wait_child(&mut children.0[0]).success(), "commit child failed or hook question deadlocked");
    assert_eq!(fs::read_to_string(answer).unwrap(), head);
    assert!(folder.join(format!("slot-{}-1", slot_count() - 1)).is_file(), "nested slot was not created");
}

#[cfg(unix)]
fn waiting_repos(tmp: &TempDir, count: usize) {
    fs::write(tmp.join("count"), count.to_string()).unwrap();
    for k in 0..count {
        let repo = init_repo(&tmp.join(&format!("repo-{k}")));
        let filter = tmp.join(&format!("filter-{k}"));
        fs::write(&filter, format!("#!/bin/sh\ntouch {}\ni=0\nwhile [ ! -e {} ]; do\n  [ \"$i\" -lt 1200 ] || exit 1\n  i=$((i + 1))\n  sleep 0.1\ndone\ncat\n", shell_quote(&tmp.join(&format!("started-{k}"))), shell_quote(&tmp.join("release")))).unwrap();
        fs::set_permissions(&filter, fs::Permissions::from_mode(0o755)).unwrap();
        git(&repo, &["config", "filter.wait.clean", &shell_quote(&filter)]);
        fs::write(repo.join(".gitattributes"), "*.wait filter=wait\n").unwrap();
        fs::write(repo.join("x.wait"), "content\n").unwrap();
    }
}

#[cfg(unix)]
fn assert_started_limit(tmp: &TempDir, count: usize, limit: usize) {
    let started = || (0..count).filter(|k| tmp.join(&format!("started-{k}")).exists()).count();
    let until = Instant::now() + DEADLINE;
    while started() < limit {
        assert!(Instant::now() < until, "timed out waiting for clean filters");
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(started(), limit, "too many git processes reached their filters");
}

#[cfg(unix)]
fn hook_child_command(repo: &Path, mode: &str) -> String {
    format!("CCVCSLIB_CAP_CHILD={mode} CCVCSLIB_CAP_REPO={} {} --exact {} --include-ignored --nocapture --test-threads=1", shell_quote(repo), shell_quote(&std::env::current_exe().unwrap()), CHILD_TEST)
}

#[cfg(unix)]
#[test]
fn two_hook_questions_share_the_nested_slot_one_at_a_time() {
    let tmp = TempDir::new("cap-hook-questions");
    waiting_repos(&tmp, 2);
    let repo = init_repo(&tmp.join("commit-repo"));
    let first = hook_child_command(&tmp.join("repo-0"), "stage");
    let second = hook_child_command(&tmp.join("repo-1"), "stage");
    write_hook(&repo, &format!("#!/bin/sh\n{first} &\na=$!\n{second} &\nb=$!\nwait $a || exit 1\nwait $b\n"));
    let mut children = Children(vec![spawn_child(&tmp, &repo, "commit")]);
    assert_started_limit(&tmp, 2, 1);
    fs::write(tmp.join("release"), "release").unwrap();
    assert!(wait_child(&mut children.0[0]).success(), "commit or hook questions failed");
    assert!(tmp.join("started-0").exists() && tmp.join("started-1").exists());
}

#[cfg(unix)]
#[test]
fn unusable_folder_limits_threads_to_n_gits() {
    let tmp = TempDir::new("cap-fallback-threads");
    let count = slot_count() + 2;
    waiting_repos(&tmp, count);
    fs::create_dir(slots(&tmp.path)).unwrap();
    fs::set_permissions(slots(&tmp.path), fs::Permissions::from_mode(0o777)).unwrap();
    let mut children = Children(vec![spawn_child(&tmp, &tmp.path, "stages")]);
    assert_started_limit(&tmp, count, slot_count());
    fs::write(tmp.join("release"), "release").unwrap();
    assert!(wait_child(&mut children.0[0]).success(), "staging threads failed");
    assert!((0..count).all(|k| tmp.join(&format!("started-{k}")).exists()));
}

#[cfg(unix)]
#[test]
fn hook_runs_hold_the_slot_named_in_their_environment() {
    for hook_name in ["pre-commit", "commit-msg"] {
        let tmp = TempDir::new("cap-hook-slot");
        let repo = init_repo(&tmp.join("repo"));
        let script = format!("#!/bin/sh\nprintf '%s' \"$CCVCSLIB_GIT_SLOT\" > {}\ntouch {}\ni=0\nwhile [ ! -e {} ]; do\n  [ \"$i\" -lt 1200 ] || exit 1\n  i=$((i + 1))\n  sleep 0.1\ndone\n", shell_quote(&tmp.join("token")), shell_quote(&tmp.join("started")), shell_quote(&tmp.join("release")));
        let hook = repo.join(".git/hooks").join(hook_name);
        fs::write(&hook, script).unwrap();
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
        let mut children = Children(vec![spawn_child(&tmp, &repo, "commit")]);
        let until = Instant::now() + DEADLINE;
        while !tmp.join("started").exists() {
            assert!(Instant::now() < until, "{hook_name} did not start");
            std::thread::sleep(Duration::from_millis(100));
        }
        let held: Vec<_> = (0..slot_count()).filter_map(|k| {
            let path = slots(&tmp.path).join(format!("slot-{k}"));
            let file = OpenOptions::new().read(true).write(true).open(&path).ok()?;
            matches!(file.try_lock(), Err(TryLockError::WouldBlock)).then_some(path)
        }).collect();
        assert_eq!(held.len(), 1, "{hook_name} must hold exactly one slot");
        assert_eq!(PathBuf::from(fs::read_to_string(tmp.join("token")).unwrap()), held[0]);
        assert!(held[0].is_absolute());
        fs::write(tmp.join("release"), "release").unwrap();
        assert!(wait_child(&mut children.0[0]).success(), "{hook_name} commit failed");
    }
}

#[cfg(unix)]
#[test]
fn hook_inherits_in_process_limit_without_taking_slot_files() {
    let tmp = TempDir::new("cap-hook-fallback");
    waiting_repos(&tmp, 2);
    let repo = init_repo(&tmp.join("commit-repo"));
    let folder = slots(&tmp.path);
    fs::create_dir(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o777)).unwrap();
    let command = hook_child_command(&tmp.path, "stages");
    write_hook(&repo, &format!("#!/bin/sh\nprintf '%s' \"$CCVCSLIB_GIT_SLOT\" > {}\n{command}\n", shell_quote(&tmp.join("token"))));
    let mut children = Children(vec![spawn_child(&tmp, &repo, "commit")]);
    assert_started_limit(&tmp, 2, 1);
    assert_eq!(fs::read_to_string(tmp.join("token")).unwrap(), "in-process");
    fs::write(tmp.join("release"), "release").unwrap();
    assert!(wait_child(&mut children.0[0]).success(), "commit or staging threads failed");
    assert!((0..2).all(|k| tmp.join(&format!("started-{k}")).exists()));
    assert!(!fs::read_dir(folder).unwrap().any(|entry| entry.unwrap().file_name().to_string_lossy().starts_with("slot-")));
}

#[test]
fn system_version() {
    let tmp = TempDir::new("system-version");
    let repo = init_repo(&tmp.join("repo"));
    let output = std::process::Command::new("git").arg("version").current_dir(&repo).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let expected = stdout.trim().strip_prefix("git version ").unwrap().trim();
    let mut numbers = expected.split(|c: char| !c.is_ascii_digit() && c != '.').next().unwrap().split('.');
    let major: u64 = numbers.next().unwrap().parse().unwrap();
    let minor: u64 = numbers.next().unwrap().parse().unwrap();
    let patch: u64 = numbers.next().unwrap_or("0").parse().unwrap();
    let answer: SystemVersion = GitVcs::default().system_version(&repo).unwrap();
    assert_eq!(answer.found, expected);
    assert_eq!(answer.meets_write_floor, (major, minor, patch) >= (2, 46, 0));
}
