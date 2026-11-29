//! Stage-all and commit-index writes to real git repositories: Tao's baseline record (`Off`) and the commit with the
//! repository's hooks (`On`).

use std::fs;
use ccvcslib::{CommitHooks, GitVcs, Vcs};
#[cfg(unix)]
use ccvcslib::VcsError;
use crate::git_fixture::git_out;
use crate::test_repo::{init_repo, TempDir};

fn write_hook(path: &std::path::Path, script: &str) {
    fs::write(path, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn stage_all_adds_new_changed_and_deleted_files_and_leaves_ignored_ones_out() {
    let tmp = TempDir::new("stage-all");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join(".gitignore"), "skip.log\n").unwrap();
    fs::write(repo.join("new.txt"), "n").unwrap();
    fs::write(repo.join("skip.log"), "s").unwrap();
    assert_eq!(GitVcs::default().stage_all(&repo), Ok(()));
    let staged = git_out(&repo, &["diff", "--cached", "--name-only"]);
    assert!(staged.lines().any(|l| l == "new.txt"), "{staged}");
    assert!(staged.lines().any(|l| l == ".gitignore"), "{staged}");
    assert!(!staged.lines().any(|l| l == "skip.log"), "{staged}");
}

#[test]
fn commit_index_records_the_given_author_runs_no_hook_and_allows_an_empty_commit() {
    let tmp = TempDir::new("commit-index");
    let repo = init_repo(&tmp.join("repo"));
    for name in ["pre-commit", "commit-msg"] {
        write_hook(&repo.join(".git/hooks").join(name), "#!/bin/sh\necho ran >> hook-marker\nexit 1\n");
    }
    let vcs = GitVcs::default();
    let first = vcs.commit_index(&repo, "Tao Baseline", "tao@example.invalid", "baseline", CommitHooks::Off).unwrap();
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), first.0);
    assert_eq!(git_out(&repo, &["log", "-1", "--format=%an <%ae>|%cn|%s"]), "Tao Baseline <tao@example.invalid>|Tao Baseline|baseline");
    let second = vcs.commit_index(&repo, "Tao Baseline", "tao@example.invalid", "again", CommitHooks::Off).unwrap();
    assert_ne!(first, second);
    assert!(!repo.join("hook-marker").exists());
}

#[cfg(unix)]
#[test]
fn commit_index_on_reports_pre_commit_refusal() {
    let tmp = TempDir::new("commit-pre-refuse");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    write_hook(&repo.join(".git/hooks/pre-commit"), "#!/bin/sh\necho ran >> pre-marker\necho pre-stdout\necho pre-stderr >&2\nexit 1\n");
    let result = GitVcs::default().commit_index(&repo, "Author", "author@example.invalid", "message", CommitHooks::On);
    let Err(VcsError::Failed(failure)) = result else { panic!("expected Failed: {result:?}") };
    assert_eq!(failure.exit_status, Some(1));
    // Git sends hook stdout to its stderr; git_run_output retaining git's stdout is tested in src/git_run_tests.rs.
    assert!(failure.message.contains("pre-stdout"), "{}", failure.message);
    assert!(failure.message.contains("pre-stderr"), "{}", failure.message);
    assert!(repo.join("pre-marker").exists());
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
}

#[cfg(unix)]
#[test]
fn commit_index_on_reports_commit_msg_refusal() {
    let tmp = TempDir::new("commit-msg-refuse");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    write_hook(&repo.join(".git/hooks/commit-msg"), "#!/bin/sh\necho ran >> msg-marker\necho msg-stdout\necho msg-stderr >&2\nexit 1\n");
    let result = GitVcs::default().commit_index(&repo, "Author", "author@example.invalid", "message", CommitHooks::On);
    let Err(VcsError::Failed(failure)) = result else { panic!("expected Failed: {result:?}") };
    assert_eq!(failure.exit_status, Some(1));
    // Git sends hook stdout to its stderr; git_run_output retaining git's stdout is tested in src/git_run_tests.rs.
    assert!(failure.message.contains("msg-stdout"), "{}", failure.message);
    assert!(failure.message.contains("msg-stderr"), "{}", failure.message);
    assert!(repo.join("msg-marker").exists());
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
}

#[cfg(unix)]
#[test]
fn commit_index_on_keeps_commit_msg_hook_edits() {
    let tmp = TempDir::new("commit-msg-edit");
    let repo = init_repo(&tmp.join("repo"));
    write_hook(&repo.join(".git/hooks/commit-msg"), "#!/bin/sh\necho hook-added-line >> \"$1\"\necho ran >> edit-marker\nexit 0\n");
    let revision = GitVcs::default().commit_index(&repo, "Author", "author@example.invalid", "original message", CommitHooks::On).unwrap();
    let message = git_out(&repo, &["log", "-1", "--format=%B"]);
    assert!(message.contains("original message"), "{message}");
    assert!(message.contains("hook-added-line"), "{message}");
    assert!(repo.join("edit-marker").exists());
    assert_eq!(revision.0, git_out(&repo, &["rev-parse", "HEAD"]));
}

#[cfg(unix)]
#[test]
fn commit_index_on_uses_repository_local_hooks_path() {
    let tmp = TempDir::new("commit-hooks-path");
    let repo = init_repo(&tmp.join("repo"));
    let hooks = repo.join("custom-hooks");
    fs::create_dir(&hooks).unwrap();
    write_hook(&hooks.join("pre-commit"), "#!/bin/sh\necho ran >> custom-marker\nexit 0\n");
    write_hook(&repo.join(".git/hooks/pre-commit"), "#!/bin/sh\necho ran >> default-marker\nexit 0\n");
    crate::test_repo::git(&repo, &["config", "core.hooksPath", hooks.to_str().unwrap()]);
    let revision = GitVcs::default().commit_index(&repo, "Author", "author@example.invalid", "message", CommitHooks::On).unwrap();
    assert_eq!(revision.0, git_out(&repo, &["rev-parse", "HEAD"]));
    assert!(repo.join("custom-marker").exists());
    assert!(!repo.join("default-marker").exists());
}

/// Set only for the child process `commit_index_ignores_the_callers_git_identity_variables` spawns.
const IDENTITY_CHILD: &str = "CCVCSLIB_COMMIT_IDENTITY_CHILD";
/// The seconds since the epoch of the author and committer dates the child inherits (2001-09-09).
const CALLER_SECONDS: &str = "1000000000";

/// The child's half: runs only inside the child process the test below spawns (a normal run returns at once), so the
/// caller's identity variables never touch this process's environment, which every test shares.
#[test]
fn child_commit_index_records_the_given_identity_dated_when_it_runs() {
    if std::env::var_os(IDENTITY_CHILD).is_none() {
        return;
    }
    let tmp = TempDir::new("commit-identity");
    let repo = init_repo(&tmp.join("repo"));
    // Whole seconds, as git records them: a commit dated when it runs is dated at or after this.
    let before = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    for hooks in [CommitHooks::Off, CommitHooks::On] {
        GitVcs::default().commit_index(&repo, "Tao Baseline", "tao@example.invalid", "baseline", hooks).unwrap();
        let recorded = git_out(&repo, &["log", "-1", "--format=%an <%ae>|%cn <%ce>|%at|%ct"]);
        let fields: Vec<&str> = recorded.split('|').collect();
        assert_eq!(fields[..2], ["Tao Baseline <tao@example.invalid>", "Tao Baseline <tao@example.invalid>"], "{hooks:?}: {recorded}");
        for (what, field) in [("author", fields[2]), ("committer", fields[3])] {
            let seconds: u64 = field.parse().unwrap();
            assert!(seconds >= before, "{hooks:?}: {what} date {seconds} is before the commit ran ({before}): {recorded}");
        }
    }
}

/// Respawns this test binary with the six identity variables set, so they are in the environment git inherits
/// without being set on this process, and runs there the child's half above and the commit test before it.
#[test]
fn commit_index_ignores_the_callers_git_identity_variables() {
    let date = format!("{CALLER_SECONDS} +0000");
    let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "git_vcs_commit_writes::child_commit_index_records_the_given_identity_dated_when_it_runs",
            "git_vcs_commit_writes::commit_index_records_the_given_author_runs_no_hook_and_allows_an_empty_commit",
            "--test-threads=1",
        ])
        .env(IDENTITY_CHILD, "1")
        .env("GIT_AUTHOR_NAME", "Caller Author")
        .env("GIT_AUTHOR_EMAIL", "author@caller.invalid")
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_NAME", "Caller Committer")
        .env("GIT_COMMITTER_EMAIL", "committer@caller.invalid")
        .env("GIT_COMMITTER_DATE", &date)
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("2 passed"), "{stdout}");
}
