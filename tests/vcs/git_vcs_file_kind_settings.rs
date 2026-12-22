// codechi:test zit
//! File-kind settings read through GitVcs, with isolated git configuration and a real index.

#![cfg(unix)]

use crate::git_fixture::git_out;
use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{FileKindSettings, GitVcs, VcsError, VcsReads};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const CHILD_DIR: &str = "CCVCSLIB_FILE_KIND_CHILD_DIR";
const CHILD_CASE: &str = "CCVCSLIB_FILE_KIND_CHILD_CASE";

fn check_index(repo: &Path, file_mode: bool, symlinks: bool) {
    let expected = FileKindSettings { file_mode, symlinks };
    assert_eq!(GitVcs::default().file_kind_settings(repo), Ok(expected));

    std::fs::write(repo.join("kind-executable"), "executable\n").unwrap();
    git(repo, &["add", "kind-executable"]);
    std::fs::set_permissions(repo.join("kind-executable"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(repo.join("kind-link"), "kind-executable").unwrap();
    let blob = git_out(repo, &["hash-object", "-w", "kind-link"]);
    git(repo, &["update-index", "--add", "--cacheinfo", "120000", &blob, "kind-link"]);
    // `git add` of a plain file over an indexed link keeps 120000 when core.symlinks is false, else records 100644.
    git(repo, &["add", "kind-executable", "kind-link"]);
    let index = git_out(repo, &["ls-files", "--stage", "--", "kind-executable", "kind-link"]);
    let entries: Vec<_> = index.lines().collect();
    assert_eq!(entries.len(), 2, "{index}");
    assert!(entries[0].starts_with(if file_mode { "100755 " } else { "100644 " }), "{index}");
    assert!(entries[1].starts_with(if symlinks { "100644 " } else { "120000 " }), "{index}");
    assert_eq!(git_out(repo, &["show", ":kind-link"]), "kind-executable");
}

#[test]
fn file_kind_settings_child() {
    let Ok(root) = std::env::var(CHILD_DIR) else { return };
    let case = std::env::var(CHILD_CASE).unwrap();
    let root = Path::new(&root);
    let repo = init_repo(&root.join("repo"));
    match case.as_str() {
        "defaults" | "global" => git(&repo, &["config", "--unset", "core.filemode"]),
        "local_false" => git(&repo, &["config", "core.filemode", "false"]),
        "symlinks_off" => git(&repo, &["config", "core.symlinks", "off"]),
        "local_over_global" => git(&repo, &["config", "core.filemode", "true"]),
        "include" => {
            let include = root.join("included.conf");
            std::fs::write(&include, "[core]\n\tfilemode = false\n").unwrap();
            git(&repo, &["config", "--unset", "core.filemode"]);
            git(&repo, &["config", "include.path", include.to_str().unwrap()]);
        }
        "worktree" => {
            git(&repo, &["config", "core.filemode", "true"]);
            git(&repo, &["config", "extensions.worktreeConfig", "true"]);
            let worktree = root.join("linked");
            add_worktree(&repo, &worktree);
            git(&worktree, &["config", "--worktree", "core.filemode", "false"]);
            check_index(&worktree, false, true);
            assert_eq!(GitVcs::default().file_kind_settings(&repo), Ok(FileKindSettings { file_mode: true, symlinks: true }));
        }
        "submodule" => {
            git(&repo, &["config", "core.filemode", "true"]);
            let sub = init_repo(&repo.join("nested"));
            let id = git_out(&sub, &["rev-parse", "HEAD"]);
            git(&repo, &["update-index", "--add", "--cacheinfo", "160000", &id, "nested"]);
            git(&sub, &["config", "core.filemode", "false"]);
            check_index(&sub, false, true);
            assert_eq!(GitVcs::default().file_kind_settings(&repo), Ok(FileKindSettings { file_mode: true, symlinks: true }));
        }
        "invalid" => {
            git(&repo, &["config", "core.filemode", "maybe"]);
            let Err(VcsError::Failed(failure)) = GitVcs::default().file_kind_settings(&repo) else {
                panic!("invalid boolean must fail");
            };
            assert!(failure.message.contains("bad boolean config value"), "{failure:?}");
            assert_eq!(failure.exit_status, Some(128));
            return;
        }
        _ => panic!("unknown case {case}"),
    }
    check_index(&repo, !matches!(case.as_str(), "local_false" | "global" | "include"), case != "symlinks_off");
}

#[test]
fn file_kind_settings_follow_git_configuration() {
    for case in ["defaults", "local_false", "symlinks_off", "global", "local_over_global", "include", "worktree", "submodule", "invalid"] {
        let tmp = TempDir::new("vcs-file-kind-settings");
        let global = tmp.join("global.conf");
        std::fs::write(&global, if matches!(case, "global" | "local_over_global") {
            "[core]\n\tfilemode = false\n"
        } else {
            ""
        }).unwrap();
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "git_vcs_file_kind_settings::file_kind_settings_child", "--test-threads=1"])
            .env(CHILD_DIR, &tmp.path)
            .env(CHILD_CASE, case)
            .env("GIT_CONFIG_GLOBAL", &global)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{case}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
        assert!(stdout.contains("1 passed"), "{case}: {stdout}");
    }
}
