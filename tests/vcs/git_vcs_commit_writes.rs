// codechi:test zut
//! Stage-all, hook-free commit-index and tree commits with repository hooks in real git repositories.

use std::fs;
use ccvcslib::{GitEnvPolicy, GitVcs, MoveRefsOutcome, ReplayOutcome, Revision, Vcs};
#[cfg(unix)]
use ccvcslib::{CommitHook, HookedCommit, Person, VcsError};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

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
    let first = vcs.commit_index(&repo, "Tao Baseline", "tao@example.invalid", "baseline").unwrap();
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), first.0);
    assert_eq!(git_out(&repo, &["log", "-1", "--format=%an <%ae>|%cn|%s"]), "Tao Baseline <tao@example.invalid>|Tao Baseline|baseline");
    let second = vcs.commit_index(&repo, "Tao Baseline", "tao@example.invalid", "again").unwrap();
    assert_ne!(first, second);
    assert!(!repo.join("hook-marker").exists());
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
    GitVcs::default().commit_index(&repo, "Tao Baseline", "tao@example.invalid", "baseline").unwrap();
    let recorded = git_out(&repo, &["log", "-1", "--format=%an <%ae>|%cn <%ce>|%at|%ct"]);
    let fields: Vec<&str> = recorded.split('|').collect();
    assert_eq!(fields[..2], ["Tao Baseline <tao@example.invalid>", "Tao Baseline <tao@example.invalid>"], "{recorded}");
    for (what, field) in [("author", fields[2]), ("committer", fields[3])] {
        let seconds: u64 = field.parse().unwrap();
        assert!(seconds >= before, "{what} date {seconds} is before the commit ran ({before}): {recorded}");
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

const HOOK_IDENTITY_CHILD: &str = "CCVCSLIB_HOOK_IDENTITY_CHILD";

#[test]
fn child_hook_identity_applies_to_replay_and_ref_writes_but_not_explicit_person_defaults() {
    if std::env::var_os(HOOK_IDENTITY_CHILD).is_none() {
        return;
    }
    let tmp = TempDir::new("hook-identity");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "user.name", "Test User"]);
    git(&repo, &["config", "user.email", "test@example.invalid"]);
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    git(&repo, &["checkout", "-qb", "topic"]);
    fs::write(repo.join("topic"), "topic\n").unwrap();
    commit_all(&repo, "topic");
    git(&repo, &["checkout", "-qb", "destination", &base.0]);
    fs::write(repo.join("destination"), "destination\n").unwrap();
    let head = Revision(commit_all(&repo, "destination"));
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let vcs = GitVcs { policy: GitEnvPolicy::Hook };
    let before = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let outcome = vcs.replay_onto(&repo, &base, "refs/heads/topic", &head, &base).unwrap();
    let ReplayOutcome::Moves(moves) = outcome else { panic!("expected replay moves: {outcome:?}") };
    let replayed = moves[0].new.as_ref().unwrap();
    let recorded = git_out(&repo, &["show", "-s", "--format=%cn <%ce>|%ct", &replayed.0]);
    let (committer, date) = recorded.split_once('|').unwrap();
    assert_eq!(committer, "Caller Committer <committer@caller.invalid>");
    assert!(date.parse::<u64>().unwrap() >= before, "{recorded}");
    assert_eq!(vcs.move_refs(&repo, &moves, None), Ok(MoveRefsOutcome::Moved));
    assert_eq!(git_out(&repo, &["log", "-g", "-1", "--format=%gn <%ge>", "refs/heads/topic"]), "Caller Committer <committer@caller.invalid>");
    let commit = vcs.commit_tree(&repo, &tree, &[head], "m", None, None).unwrap();
    assert_eq!(git_out(&repo, &["show", "-s", "--format=%an <%ae>|%cn <%ce>", &commit.0]), "Test User <test@example.invalid>|Test User <test@example.invalid>");
}

#[test]
fn hook_keeps_caller_identity_for_replay_and_ref_writes() {
    let date = format!("{CALLER_SECONDS} +0000");
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "git_vcs_commit_writes::child_hook_identity_applies_to_replay_and_ref_writes_but_not_explicit_person_defaults", "--test-threads=1"])
        .env(HOOK_IDENTITY_CHILD, "1")
        .env("GIT_AUTHOR_NAME", "Caller Author")
        .env("GIT_AUTHOR_EMAIL", "author@caller.invalid")
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_NAME", "Caller Committer")
        .env("GIT_COMMITTER_EMAIL", "committer@caller.invalid")
        .env("GIT_COMMITTER_DATE", &date)
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[cfg(unix)]
fn hook_repo(tmp: &TempDir) -> (std::path::PathBuf, Revision, Revision) {
    let repo = init_repo(&tmp.join("repo"));
    crate::test_repo::git(&repo, &["config", "user.name", "Test User"]);
    crate::test_repo::git(&repo, &["config", "user.email", "test@example.invalid"]);
    let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    (repo, head, tree)
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files() {
    for (case, pre, msg, expected_hook, exit) in [
        ("committed", "exit 0", "exit 0", None, 0),
        ("pre", "echo first; echo second >&2; exit 7", "exit 0", Some(CommitHook::PreCommit), 7),
        ("message", "exit 0", "echo first; echo second >&2; exit 9", Some(CommitHook::CommitMsg), 9),
        ("signal", "kill -9 $$", "exit 0", Some(CommitHook::PreCommit), 137),
    ] {
        let tmp = TempDir::new("hook-outcome");
        let (repo, head, tree) = hook_repo(&tmp);
        let index_path = tmp.join("private-index");
        let msg_path = tmp.join("message-path");
        let pre_script = format!("#!/bin/sh\nprintf '%s' \"$GIT_INDEX_FILE\" > '{}'\n{pre}\n", index_path.display());
        let msg_script = format!("#!/bin/sh\nprintf '%s' \"$1\" > '{}'\n{msg}\n", msg_path.display());
        write_hook(&repo.join(".git/hooks/pre-commit"), &pre_script);
        write_hook(&repo.join(".git/hooks/commit-msg"), &msg_script);
        let index = fs::read(repo.join(".git/index")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let file = fs::read(repo.join("README.md")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let objects = git_out(&repo, &["count-objects"]);
        let answer = GitVcs::default().commit_with_hooks(&repo, &tree, std::slice::from_ref(&head), "message", None, None)
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        match (expected_hook, answer) {
            (None, HookedCommit::Committed { message, .. }) => assert_eq!(message, "message", "{case}"),
            (Some(expected), HookedCommit::Refused { hook, exit: actual, output }) => {
                assert_eq!(hook, expected, "{case}");
                assert_eq!(actual, exit, "{case}");
                if case == "signal" { assert!(output.contains("died of signal"), "{case}: {output}"); }
                else { assert!(output.contains("first\nsecond\n"), "{case}: {output}"); }
                assert_eq!(git_out(&repo, &["count-objects"]), objects, "{case}: a commit was written");
            }
            (_, answer) => panic!("{case}: {answer:?}"),
        }
        assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head.0, "{case}");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap_or_else(|e| panic!("{case}: {e:?}")), index, "{case}");
        assert_eq!(fs::read(repo.join("README.md")).unwrap_or_else(|e| panic!("{case}: {e:?}")), file, "{case}");
        let private_index = fs::read_to_string(index_path).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert!(std::path::Path::new(&private_index).is_absolute(), "{case}: {private_index}");
        assert!(!std::path::Path::new(&private_index).exists(), "{case}");
        if matches!(expected_hook, Some(CommitHook::PreCommit)) {
            assert!(!msg_path.exists(), "{case}: commit-msg ran");
        } else {
            let private_message = fs::read_to_string(msg_path).unwrap_or_else(|e| panic!("{case}: {e:?}"));
            assert!(std::path::Path::new(&private_message).is_absolute(), "{case}: {private_message}");
            assert!(!std::path::Path::new(&private_message).exists(), "{case}");
        }
    }
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_uses_edited_message_byte_for_byte() {
    let tmp = TempDir::new("hook-message");
    let (repo, head, tree) = hook_repo(&tmp);
    let marker = tmp.join("pre-commit-ran");
    write_hook(&repo.join(".git/hooks/pre-commit"), &format!("#!/bin/sh\necho ran > '{}'\n", marker.display()));
    write_hook(&repo.join(".git/hooks/commit-msg"), "#!/bin/sh\nprintf '\\nEdited: yes\\n\\n' >> \"$1\"\n");
    let author = Person { name: "Hook Author".into(), email: "author@example.invalid".into(), date: "1700000000 +0100".into() };
    let committer = Person { name: "Hook Committer".into(), email: "committer@example.invalid".into(), date: "1700000000 +0100".into() };
    let answer = GitVcs::default().commit_with_hooks(&repo, &tree, &[head], "original", Some(author), Some(committer)).unwrap();
    let HookedCommit::Committed { commit, message } = answer else { panic!("{answer:?}") };
    assert_eq!(fs::read_to_string(marker).unwrap(), "ran\n");
    assert_eq!(message, "original\nEdited: yes\n\n");
    let object = std::process::Command::new("git").args(["cat-file", "commit", &commit.0]).current_dir(&repo).output().unwrap();
    assert!(object.status.success());
    let split = object.stdout.windows(2).position(|bytes| bytes == b"\n\n").unwrap() + 2;
    let headers = std::str::from_utf8(&object.stdout[..split]).unwrap();
    assert!(headers.lines().any(|line| line == "author Hook Author <author@example.invalid> 1700000000 +0100"), "{headers}");
    assert!(headers.lines().any(|line| line == "committer Hook Committer <committer@example.invalid> 1700000000 +0100"), "{headers}");
    assert_eq!(&object.stdout[split..], b"original\nEdited: yes\n\n");
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_respects_relative_hooks_path_and_skips_missing_or_nonexecutable_hooks() {
    use std::os::unix::fs::PermissionsExt;
    for case in ["relative", "missing", "nonexecutable"] {
        let tmp = TempDir::new("hook-discovery");
        let (repo, head, tree) = hook_repo(&tmp);
        let hooks = repo.join("custom-hooks");
        fs::create_dir(&hooks).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        crate::test_repo::git(&repo, &["config", "core.hooksPath", "custom-hooks"]);
        if case != "missing" {
            let hook = hooks.join("pre-commit");
            write_hook(&hook, "#!/bin/sh\necho ran > marker\nexit 0\n");
            if case == "nonexecutable" { fs::set_permissions(hook, fs::Permissions::from_mode(0o644)).unwrap_or_else(|e| panic!("{case}: {e:?}")); }
        }
        let answer = GitVcs::default().commit_with_hooks(&repo, &tree, &[head], "message", None, None)
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert!(matches!(answer, HookedCommit::Committed { .. }), "{case}: {answer:?}");
        assert_eq!(repo.join("marker").exists(), case == "relative", "{case}");
    }
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages() {
    for case in ["git add", "edit unstaged", "unmerged"] {
        let tmp = TempDir::new("hook-index");
        let (repo, head, tree) = hook_repo(&tmp);
        fs::write(repo.join("index-only"), "staged").unwrap_or_else(|e| panic!("{case}: {e:?}"));
        crate::test_repo::git(&repo, &["add", "index-only"]);
        fs::write(repo.join("added-by-hook"), "untracked").unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let marker = tmp.join("staged");
        let script = match case {
            "git add" => format!("git ls-files > '{}'\ngit add added-by-hook", marker.display()),
            "edit unstaged" => "printf 'unstaged edit' > README.md".to_string(),
            "unmerged" => "b=$(git hash-object -w README.md)\nprintf '100644 %s 1\\tconflict\\n100644 %s 2\\tconflict\\n100644 %s 3\\tconflict\\n' $b $b $b | git update-index --index-info".to_string(),
            _ => unreachable!(),
        };
        write_hook(&repo.join(".git/hooks/pre-commit"), &format!("#!/bin/sh\nset -e\n{script}\n"));
        write_hook(&repo.join(".git/hooks/commit-msg"), "#!/bin/sh\nexit 0\n");
        let index = fs::read(repo.join(".git/index")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let objects = ["cat-file", "--batch-all-objects", "--batch-check=%(objecttype)"];
        let commits_before = git_out(&repo, &objects).lines().filter(|line| *line == "commit").count();
        let answer = GitVcs::default().commit_with_hooks(&repo, &tree, std::slice::from_ref(&head), "message", None, None);
        assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head.0, "{case}");
        assert_eq!(fs::read(repo.join(".git/index")).unwrap_or_else(|e| panic!("{case}: {e:?}")), index, "{case}");
        if case == "unmerged" {
            assert_eq!(git_out(&repo, &objects).lines().filter(|line| *line == "commit").count(), commits_before, "{case}: a commit was written");
            let Err(VcsError::Failed(failure)) = answer else { panic!("{case}: {answer:?}") };
            assert!(failure.message.contains("conflict: unmerged"), "{case}: {}", failure.message);
        } else {
            let Ok(HookedCommit::Committed { commit, .. }) = answer else { panic!("{case}: {answer:?}") };
            let actual_tree = git_out(&repo, &["rev-parse", &format!("{}^{{tree}}", commit.0)]);
            if case == "git add" {
                assert_eq!(fs::read_to_string(marker).unwrap_or_else(|e| panic!("{case}: {e:?}")), "README.md\nsrc/deep/sub/leaf.ts\n", "{case}");
                assert_ne!(actual_tree, tree.0, "{case}: hook staging was not committed");
                assert_eq!(git_out(&repo, &["show", &format!("{}:added-by-hook", commit.0)]), "untracked", "{case}");
            } else {
                assert_eq!(actual_tree, tree.0, "{case}");
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_partial_copy_keeps_outside_cone_entries() {
    for (case, sparse_index, present) in [
        ("absent, full index", false, false),
        ("absent, sparse index", true, false),
        ("present on disk, full index", false, true),
        ("present on disk, sparse index", true, true),
    ] {
        let tmp = TempDir::new("hook-sparse");
        let (repo, _, _) = hook_repo(&tmp);
        fs::create_dir(repo.join("outside")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        fs::write(repo.join("outside/file"), "outside\n").unwrap_or_else(|e| panic!("{case}: {e:?}"));
        crate::test_repo::git(&repo, &["add", "outside/file"]);
        crate::test_repo::git(&repo, &["commit", "-m", "outside"]);
        let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
        let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
        let init = if sparse_index { vec!["sparse-checkout", "init", "--cone", "--sparse-index"] } else { vec!["sparse-checkout", "init", "--cone"] };
        crate::test_repo::git(&repo, &init);
        crate::test_repo::git(&repo, &["sparse-checkout", "set", "src"]);
        assert!(!repo.join("outside/file").exists(), "{case}");
        if present {
            fs::create_dir_all(repo.join("outside")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
            fs::write(repo.join("outside/file"), "outside on disk\n").unwrap_or_else(|e| panic!("{case}: {e:?}"));
        }
        let index = fs::read(repo.join(".git/index")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let marker = tmp.join("status");
        let script = if present { "#!/bin/sh\nexit 0\n".to_string() } else { format!("#!/bin/sh\ngit status --porcelain > '{}'\n", marker.display()) };
        write_hook(&repo.join(".git/hooks/pre-commit"), &script);
        let answer = GitVcs::default().commit_with_hooks(&repo, &tree, &[head], "message", None, None)
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert!(matches!(answer, HookedCommit::Committed { .. }), "{case}: {answer:?}");
        if present {
            assert_eq!(fs::read_to_string(repo.join("outside/file")).unwrap_or_else(|e| panic!("{case}: {e:?}")), "outside on disk\n", "{case}");
        } else {
            assert_eq!(fs::read_to_string(marker).unwrap_or_else(|e| panic!("{case}: {e:?}")), "", "{case}");
            assert!(!repo.join("outside/file").exists(), "{case}");
        }
        assert_eq!(fs::read(repo.join(".git/index")).unwrap_or_else(|e| panic!("{case}: {e:?}")), index, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_private_index_marks_only_absent_entries_outside_the_cone() {
    for (case, sparse_index) in [("full index", false), ("sparse index", true)] {
        let tmp = TempDir::new("hook-sparse-added");
        let (repo, _, _) = hook_repo(&tmp);
        fs::create_dir(repo.join("a")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        fs::write(repo.join("a/file"), "a contents\n").unwrap_or_else(|e| panic!("{case}: {e:?}"));
        crate::test_repo::git(&repo, &["add", "a/file"]);
        crate::test_repo::git(&repo, &["commit", "-q", "-m", "cone a"]);
        crate::test_repo::git(&repo, if sparse_index {
            &["sparse-checkout", "init", "--cone", "--sparse-index"]
        } else {
            &["sparse-checkout", "init", "--cone"]
        });
        crate::test_repo::git(&repo, &["sparse-checkout", "set", "a"]);
        fs::create_dir(repo.join("b")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        fs::write(repo.join("b/new"), "b/new bytes\n").unwrap_or_else(|e| panic!("{case}: {e:?}"));
        crate::test_repo::git(&repo, &["add", "--sparse", "b/new"]);
        crate::test_repo::git(&repo, &["commit", "-q", "-m", "b/new"]);
        let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
        let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
        assert!(!repo.join("src/deep/sub/leaf.ts").exists(), "{case}");
        let listing = tmp.join("listing");
        write_hook(&repo.join(".git/hooks/pre-commit"), &format!("#!/bin/sh\ngit ls-files -t > '{}'\n", listing.display()));
        let answer = GitVcs::default().commit_with_hooks(&repo, &tree, &[head], "message", None, None)
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert!(matches!(answer, HookedCommit::Committed { .. }), "{case}: {answer:?}");
        let listing = fs::read_to_string(listing).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let lines: Vec<&str> = listing.lines().collect();
        assert!(lines.contains(&"H b/new"), "{case}: {listing}");
        assert!(lines.contains(&"S src/deep/sub/leaf.ts"), "{case}: {listing}");
        assert_eq!(fs::read(repo.join("b/new")).unwrap_or_else(|e| panic!("{case}: {e:?}")), b"b/new bytes\n", "{case}");
    }
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_does_not_run_post_index_change() {
    for (case, partial, staging) in [("full", false, false), ("partial", true, false), ("staging", false, true)] {
        let tmp = TempDir::new("hook-post-index-change");
        let (repo, head, tree) = hook_repo(&tmp);
        if partial {
            crate::test_repo::git(&repo, &["sparse-checkout", "init", "--cone"]);
            crate::test_repo::git(&repo, &["sparse-checkout", "set", "src"]);
        }
        let marker = tmp.join("post-index-change");
        let flag = tmp.join("pre-commit-finished-staging");
        let post = if staging {
            format!("[ -e '{}' ] && echo ran >> '{}'; exit 0", flag.display(), marker.display())
        } else {
            format!("echo ran >> '{}'", marker.display())
        };
        write_hook(&repo.join(".git/hooks/post-index-change"), &format!("#!/bin/sh\n{post}\n"));
        let pre = if staging {
            fs::write(repo.join("added-by-hook"), "staged by hook").unwrap_or_else(|e| panic!("{case}: {e:?}"));
            format!("git add added-by-hook || exit $?\ntouch '{}'", flag.display())
        } else {
            "exit 0".to_string()
        };
        write_hook(&repo.join(".git/hooks/pre-commit"), &format!("#!/bin/sh\n{pre}\n"));
        let answer = GitVcs::default().commit_with_hooks(&repo, &tree, &[head], "message", None, None)
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert!(matches!(answer, HookedCommit::Committed { .. }), "{case}: {answer:?}");
        assert!(!marker.exists(), "{case}: post-index-change ran");
    }
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_runs_hooks_in_bare_repository() {
    let tmp = TempDir::new("hook-bare");
    let (repo, head, tree) = hook_repo(&tmp);
    let bare = tmp.join("bare.git");
    crate::test_repo::git(&repo, &["clone", "--bare", repo.to_str().unwrap(), bare.to_str().unwrap()]);
    crate::test_repo::own_config(&bare);
    crate::test_repo::git(&bare, &["config", "user.name", "Test User"]);
    crate::test_repo::git(&bare, &["config", "user.email", "test@example.invalid"]);
    write_hook(&bare.join("hooks/pre-commit"), "#!/bin/sh\npwd > bare-marker\n");
    let answer = GitVcs::default().commit_with_hooks(&bare, &tree, &[head], "message", None, None).unwrap();
    assert!(matches!(answer, HookedCommit::Committed { .. }), "{answer:?}");
    assert_eq!(fs::canonicalize(fs::read_to_string(bare.join("bare-marker")).unwrap().trim()).unwrap(), fs::canonicalize(bare).unwrap());
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_preserves_caller_locale_and_scrubs_hook_environment() {
    const CHILD: &str = "CCVCSLIB_HOOK_ENV_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let caller_index = std::env::temp_dir().join("ccvcslib-caller-index-do-not-use");
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "git_vcs_commit_writes::commit_with_hooks_preserves_caller_locale_and_scrubs_hook_environment"])
            .env(CHILD, "1")
            .env("LC_ALL", "en_US.UTF-8")
            .env("GIT_LITERAL_PATHSPECS", "1")
            .env("GIT_INDEX_FILE", &caller_index)
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && stdout.contains("1 passed"), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
        return;
    }
    let tmp = TempDir::new("hook-env");
    let (repo, head, tree) = hook_repo(&tmp);
    let marker = tmp.join("env");
    write_hook(&repo.join(".git/hooks/pre-commit"), &format!("#!/bin/sh\nenv > '{}'\n", marker.display()));
    let answer = GitVcs::default().commit_with_hooks(&repo, &tree, &[head], "message", None, None).unwrap();
    assert!(matches!(answer, HookedCommit::Committed { .. }), "{answer:?}");
    let env = fs::read_to_string(marker).unwrap();
    let vars: std::collections::HashMap<_, _> = env.lines().filter_map(|line| line.split_once('=')).collect();
    assert_eq!(vars.get("GIT_TERMINAL_PROMPT"), Some(&"0"));
    assert!(!vars.contains_key("CCVCSLIB_IN_GIT"));
    let slot = std::path::Path::new(vars.get("CCVCSLIB_GIT_SLOT").unwrap());
    assert!(slot.is_absolute());
    assert!(slot.file_name().unwrap().to_str().unwrap().starts_with("slot-"));
    assert!(slot.parent().unwrap().file_name().unwrap().to_str().unwrap().starts_with("ccvcslib-git-slots"));
    assert_eq!(vars.get("GIT_EDITOR"), Some(&":"));
    assert_eq!(vars.get("LC_ALL"), Some(&"en_US.UTF-8"));
    let private_index = vars.get("GIT_INDEX_FILE").unwrap();
    assert!(!private_index.is_empty());
    assert_ne!(std::path::Path::new(private_index), std::path::Path::new(&std::env::var_os("GIT_INDEX_FILE").unwrap()));
    for absent in ["GIT_OPTIONAL_LOCKS", "GIT_NO_REPLACE_OBJECTS", "GIT_GRAFT_FILE", "GIT_ADVICE", "GIT_LITERAL_PATHSPECS"] {
        assert!(!vars.contains_key(absent), "{absent}: {env}");
    }
}
