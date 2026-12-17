// codechi:test zut
//! Configuration keys' values with their scope and file, read through GitVcs with isolated git configuration.

use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{ConfigScope, GitVcs, VcsError, VcsFailure, VcsReads};
use std::path::{Path, PathBuf};
use std::process::Command;

const CHILD_DIR: &str = "CCVCSLIB_CONFIG_ORIGIN_CHILD_DIR";
const CHILD_CASE: &str = "CCVCSLIB_CONFIG_ORIGIN_CHILD_CASE";

type Expected = (PathBuf, &'static str, &'static str, ConfigScope, PathBuf);

fn check_unset_or_error(case: &str, root: &Path, repo: &Path, vcs: &GitVcs) -> bool {
    match case {
        "unset" => assert_eq!(vcs.config_origin(repo, "example.setting"), Ok(None), "{case}"),
        "missing" => assert_eq!(vcs.config_origin(&root.join("missing"), "example.setting"), Err(VcsError::NotAWorkingCopy), "{case}"),
        "refused" => {
            for (label, key) in [("option", "--global"), ("newline", "example.\nsetting"), ("nul", "example.\0setting"), ("carriage return", "example.\rsetting")] {
                assert_eq!(vcs.config_origin(&root.join("missing"), key), Err(VcsError::Failed(VcsFailure::from("not a config key"))), "{label}");
            }
        }
        "nodot" => {
            let Err(VcsError::Failed(failure)) = vcs.config_origin(repo, "nodot") else { panic!("{case}: expected Failed") };
            assert!(failure.message.contains("key does not contain a section: nodot"), "{case}: {failure:?}");
            assert_eq!(failure.exit_status, Some(1), "{case}");
        }
        _ => return false,
    }
    true
}

fn local_setting(case: &str, repo: &Path) -> Expected {
    let config = repo.join(".git/config");
    match case {
        "local_over_global" => {
            git(repo, &["config", "example.setting", "local"]);
            (repo.join("src/deep"), "example.setting", "local", ConfigScope::Local, config)
        }
        "empty" | "twice" | "multiline" | "dot_git" => {
            let value = match case { "empty" => "", "multiline" => "first\nsecond", _ => "second" };
            if case == "twice" { git(repo, &["config", "--add", "example.setting", "first"]); }
            git(repo, &["config", "--add", "example.setting", value]);
            let dir = if case == "dot_git" { repo.join(".git") } else { repo.to_path_buf() };
            (dir, "example.setting", value, ConfigScope::Local, config)
        }
        "no_crate_override" => {
            git(repo, &["config", "diff.autoRefreshIndex", "true"]);
            (repo.to_path_buf(), "diff.autoRefreshIndex", "true", ConfigScope::Local, config)
        }
        _ => panic!("unknown local case {case}"),
    }
}

fn linked_setting(case: &str, root: &Path, repo: &Path) -> Expected {
    git(repo, &["config", "example.setting", "common"]);
    git(repo, &["config", "extensions.worktreeConfig", "true"]);
    let linked = root.join("linked");
    add_worktree(repo, &linked);
    if case == "worktree" {
        git(&linked, &["config", "--worktree", "example.setting", "worktree"]);
        (linked, "example.setting", "worktree", ConfigScope::Worktree, repo.join(".git/worktrees/linked/config.worktree"))
    } else {
        (linked, "example.setting", "common", ConfigScope::Local, repo.join(".git/config"))
    }
}

fn expected_setting(case: &str, root: &Path, repo: &Path) -> Expected {
    match case {
        "global" | "global_relative_outside" => (root.to_path_buf(), "example.setting", "global", ConfigScope::Global, root.join("global.conf")),
        "global_relative_subfolder" => {
            let global = repo.join("global.conf");
            std::fs::write(&global, "[example]\n setting = global\n").unwrap();
            (repo.join("src/deep"), "example.setting", "global", ConfigScope::Global, global)
        }
        "system" => (root.to_path_buf(), "example.setting", "system", ConfigScope::System, root.join("system.conf")),
        "local_over_global" | "empty" | "twice" | "multiline" | "dot_git" | "no_crate_override" => local_setting(case, repo),
        "include" => {
            let included = root.join("included.conf");
            std::fs::write(&included, "[example]\n setting = included\n").unwrap();
            git(repo, &["config", "include.path", included.to_str().unwrap()]);
            (repo.to_path_buf(), "example.setting", "included", ConfigScope::Local, included)
        }
        "worktree" | "common" => linked_setting(case, root, repo),
        "bare" | "bare_relative" => {
            let bare = root.join("bare");
            std::fs::create_dir(&bare).unwrap();
            git(&bare, &["init", "--bare", "-q"]);
            git(&bare, &["config", "example.setting", "bare"]);
            let dir = if case == "bare_relative" { PathBuf::from("bare") } else { bare.clone() };
            (dir, "example.setting", "bare", ConfigScope::Local, bare.join("config"))
        }
        _ => panic!("unknown case {case}"),
    }
}

#[test]
fn config_origin_child() {
    let Ok(root) = std::env::var(CHILD_DIR) else { return };
    let case = std::env::var(CHILD_CASE).unwrap();
    let root = Path::new(&root);
    let repo = init_repo(&root.join("repo"));
    let vcs = GitVcs::default();
    if check_unset_or_error(&case, root, &repo, &vcs) { return; }

    let (dir, key, value, scope, origin) = expected_setting(&case, root, &repo);
    let result = vcs.config_origin(&dir, key);
    assert!(result.is_ok(), "{case}: {result:?}");
    let setting = result.unwrap().unwrap();
    assert_eq!(setting.value, value, "{case}");
    assert_eq!(setting.scope, scope, "{case}");
    assert!(setting.origin.is_absolute(), "{case}: {:?}", setting.origin);
    assert_eq!(std::fs::canonicalize(&setting.origin).unwrap(), std::fs::canonicalize(&origin).unwrap(), "{case}");
}

#[test]
fn config_origin_follows_git_configuration() {
    for case in ["unset", "global", "local_over_global", "empty", "twice", "include", "worktree", "common", "bare", "system", "multiline", "nodot", "refused", "missing", "dot_git", "no_crate_override", "bare_relative", "global_relative_subfolder", "global_relative_outside"] {
        let tmp = TempDir::new("vcs-config-origin");
        let global = tmp.join("global.conf");
        let system = tmp.join("system.conf");
        std::fs::write(&global, if matches!(case, "global" | "local_over_global" | "global_relative_outside") { "[example]\n setting = global\n" } else { "" }).unwrap();
        std::fs::write(&system, "[example]\n setting = system\n").unwrap();
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args(["--exact", "git_vcs_config_origin::config_origin_child", "--test-threads=1"])
            .env(CHILD_DIR, &tmp.path)
            .env(CHILD_CASE, case)
            .env("GIT_CONFIG_GLOBAL", &global)
            .env("GIT_CONFIG_SYSTEM", &system)
            .env_remove("GIT_CONFIG_PARAMETERS")
            .env_remove("GIT_CONFIG_COUNT");
        if matches!(case, "global_relative_outside" | "global_relative_subfolder") { cmd.env("GIT_CONFIG_GLOBAL", "global.conf"); }
        if case == "bare_relative" { cmd.current_dir(&tmp.path); }
        if case == "system" { cmd.env_remove("GIT_CONFIG_NOSYSTEM"); } else { cmd.env("GIT_CONFIG_NOSYSTEM", "1"); }
        let out = cmd.output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{case}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
        assert!(stdout.contains("1 passed"), "{case}: {stdout}");
    }
}
