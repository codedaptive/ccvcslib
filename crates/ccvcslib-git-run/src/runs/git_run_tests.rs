// codechi:test zit
use ccvcslib_run_api::GitReply;
use crate::git_run;
use crate::TempDir;
use ccvcslib_data::GitEnvPolicy;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A new, empty git repository at `dir`, made with the repository-redirecting variables removed so an inherited
/// GIT_DIR cannot point the init elsewhere.
fn init_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).expect("mkdir");
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::null())
        .status()
        .expect("git runs");
    assert!(status.success(), "git init failed in {}", dir.display());
    dir.to_path_buf()
}

/// Asserts `reply` is `git rev-parse --show-toplevel`'s answer for `repo`: `Ok` with stdout kept as written, so ending
/// in exactly one `\n`, and the rest naming the folder `repo`. The folder is compared as a `Path`, component by
/// component, not as text, because git on Windows writes `C:/...` where the path is `C:\...`. `label` names the case.
fn assert_top_level(reply: &GitReply, repo: &Path, label: &str) {
    let GitReply::Ok(stdout) = reply else {
        panic!("{label}: {reply:?}");
    };
    let text = std::str::from_utf8(stdout).expect("utf-8 top level");
    let line = text.strip_suffix('\n').unwrap_or_else(|| panic!("{label}: no line end in {text:?}"));
    assert!(!line.ends_with('\n'), "{label}: more than one line end in {text:?}");
    assert_eq!(Path::new(line), repo, "{label}");
}

#[test]
fn a_successful_call_is_its_untrimmed_stdout() {
    let tmp = TempDir::new("grun-ok");
    let repo = init_repo(&tmp.join("repo"));
    let reply = git_run(&repo, &["rev-parse", "--show-toplevel"], GitEnvPolicy::Lifecycle);
    assert_top_level(&reply, &repo, "rev-parse");
}

#[test]
fn a_failing_call_is_its_exit() {
    // Outside a repository rev-parse dies with git's fatal exit, 128.
    let tmp = TempDir::new("grun-fail");
    let reply = git_run(&tmp.path, &["rev-parse", "--show-toplevel"], GitEnvPolicy::Hook);
    assert!(matches!(reply, GitReply::Exit { status: Some(128), .. }), "{reply:?}");
}

#[cfg(unix)]
#[test]
fn a_git_flooding_stderr_is_drained_and_answers() {
    assert_stderr_drained("sh -c 'yes flooded-stderr-line | head -c 1000000 >&2; exit 3'");
}

#[cfg(windows)]
#[test]
fn a_git_flooding_stderr_is_drained_and_answers_on_windows() {
    assert_stderr_drained("yes flooded-stderr-line | head -c 1000000 >&2; exit 3");
}

fn assert_stderr_drained(flood: &str) {
    let tmp = TempDir::new("grun-noisy");
    let repo = init_repo(&tmp.join("repo"));
    let bare = tmp.join("remote.git");
    for args in [
        ["init", "-q", "--bare", bare.to_str().unwrap()],
        ["remote", "add", "origin", bare.to_str().unwrap()],
        ["config", "--local", "remote.origin.uploadpack", flood],
    ] {
        let status = Command::new("git")
            .args(args)
            .current_dir(&repo)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_COMMON_DIR")
            .stdin(Stdio::null())
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?} failed");
    }
    let reply = git_run(&repo, &["ls-remote", "--tags", "origin"], GitEnvPolicy::Lifecycle);
    let GitReply::Exit { stderr, .. } = reply else { panic!("not git's exit: {reply:?}") };
    assert_eq!(stderr.lines().take_while(|line| *line == "flooded-stderr-line").count(), 50_000);
}

#[test]
fn git_run_output_keeps_stdout_on_a_failed_exit() {
    let tmp = TempDir::new("grun-output-fail");
    let repo = init_repo(&tmp.join("repo"));
    let hooks = tmp.join("hooks");
    std::fs::create_dir(&hooks).unwrap();
    let hooks_config = format!("core.hooksPath={}", hooks.display());
    std::fs::write(repo.join("changed.txt"), "before\n").unwrap();
    let added = git_run(&repo, &["-c", &hooks_config, "add", "--", "changed.txt"], GitEnvPolicy::Lifecycle);
    assert!(matches!(added, GitReply::Ok(_)), "{added:?}");
    let committed = git_run(
        &repo,
        &["-c", &hooks_config, "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
          "-c", "commit.gpgsign=false", "commit", "-q", "-m", "initial"],
        GitEnvPolicy::Lifecycle,
    );
    assert!(matches!(committed, GitReply::Ok(_)), "{committed:?}");
    std::fs::write(repo.join("changed.txt"), "after\n").unwrap();
    let output = crate::git_run_output(
        &repo, &["diff", "--exit-code"], GitEnvPolicy::Lifecycle, &[], None, ccvcslib_run_api::GitLimit::Bounded,
    ).expect("git runs");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("changed.txt"), "{stdout}");
}

/// Set by `inherited_git_variables_are_removed_in_a_child_process` for the child it spawns: the repository the
/// child asks git about.
const CHILD_REPO: &str = "CCVCSLIB_GIT_RUN_CHILD_REPO";
/// The repository the child's inherited `GIT_DIR` and `GIT_WORK_TREE` point at.
const CHILD_FOREIGN: &str = "CCVCSLIB_GIT_RUN_CHILD_FOREIGN";

/// The child's half: runs only inside the child process the test below spawns (a normal run returns at once),
/// so the inherited `GIT_*` variables never touch this process's environment, which every test shares.
#[test]
fn child_answers_from_its_cwd_despite_inherited_git_variables() {
    let (Ok(repo), Ok(foreign)) = (std::env::var(CHILD_REPO), std::env::var(CHILD_FOREIGN)) else {
        return;
    };
    // The inherited variables do redirect a plain git call: without the removal the answer would be `foreign`.
    let plain = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(&repo)
        .output()
        .expect("git runs");
    assert_eq!(Path::new(String::from_utf8_lossy(&plain.stdout).trim()), Path::new(&foreign));
    for policy in [GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook] {
        let reply = git_run(Path::new(&repo), &["rev-parse", "--show-toplevel"], policy);
        assert_top_level(&reply, Path::new(&repo), &format!("{policy:?}"));
    }
}

#[cfg(unix)]
#[test]
fn child_sees_safe_git_environment_for_both_policies() {
    if std::env::var_os("CCVCSLIB_GIT_RUN_ENV_CHILD").is_none() {
        return;
    }
    let tmp = TempDir::new("grun-safe-env");
    let repo = init_repo(&tmp.join("repo"));
    let mut failures = Vec::new();
    for policy in [GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook] {
        let reply = git_run(&repo, &["-c", "alias.showenv=!env", "showenv"], policy);
        let GitReply::Ok(stdout) = reply else {
            panic!("{policy:?}: {reply:?}");
        };
        let stdout = String::from_utf8(stdout).expect("utf-8 environment");
        let expected_lines = [
            "GIT_TERMINAL_PROMPT=0",
            "GIT_OPTIONAL_LOCKS=0",
            "GIT_NO_LAZY_FETCH=1",
            "GIT_NO_REPLACE_OBJECTS=1",
            "GIT_GRAFT_FILE=/dev/null",
            "GIT_ADVICE=0",
        ];
        for expected in expected_lines {
            if !stdout.lines().any(|line| line == expected) {
                failures.push(format!("{policy:?}: missing {expected}"));
            }
        }
        // git hands its `-c` pairs to an alias as GIT_CONFIG_PARAMETERS; the key is matched in any case (2.56 keeps it)
        let parameters = stdout.lines().find(|line| line.starts_with("GIT_CONFIG_PARAMETERS="));
        if !parameters.is_some_and(|line| line.to_ascii_lowercase().contains("diff.autorefreshindex")) {
            failures.push(format!("{policy:?}: no diff.autorefreshindex in GIT_CONFIG_PARAMETERS"));
        }
        if stdout.lines().any(|line| line.starts_with("GIT_GLOB_PATHSPECS=")) {
            failures.push(format!("{policy:?}: GIT_GLOB_PATHSPECS was inherited"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn inherited_git_controls_are_sanitized_in_a_child_process() {
    let out = Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "runs::git_run_integration::child_sees_safe_git_environment_for_both_policies",
            "--test-threads=1",
        ])
        .env("CCVCSLIB_GIT_RUN_ENV_CHILD", "1")
        .env("GIT_TERMINAL_PROMPT", "1")
        .env("GIT_OPTIONAL_LOCKS", "1")
        .env("GIT_GLOB_PATHSPECS", "1")
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[test]
fn inherited_git_variables_are_removed_in_a_child_process() {
    let tmp = TempDir::new("grun-env");
    let repo = init_repo(&tmp.join("repo"));
    let foreign = init_repo(&tmp.join("foreign"));
    let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "runs::git_run_integration::child_answers_from_its_cwd_despite_inherited_git_variables",
            "--test-threads=1",
        ])
        .env(CHILD_REPO, &repo)
        .env(CHILD_FOREIGN, &foreign)
        .env("GIT_DIR", foreign.join(".git"))
        .env("GIT_WORK_TREE", &foreign)
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("1 passed"), "{stdout}");
}
