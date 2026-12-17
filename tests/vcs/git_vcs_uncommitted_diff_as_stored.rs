// codechi:test zut
//! Tracked diffs as stored under each repository's git configuration.

#![cfg(unix)]

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, VcsReads};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const CHILD_DIR: &str = "CCVCSLIB_STORED_DIFF_CHILD_DIR";
const CHILD_CASE: &str = "CCVCSLIB_STORED_DIFF_CHILD_CASE";

#[test]
fn uncommitted_diff_as_stored_child() {
    let Ok(root) = std::env::var(CHILD_DIR) else { return };
    let case = std::env::var(CHILD_CASE).unwrap();
    let parent = init_repo(&Path::new(&root).join("repo"));
    let repo = if case == "nested" {
        git(&parent, &["config", "core.filemode", "true"]);
        init_repo(&parent.join("nested"))
    } else {
        parent
    };
    match case.as_str() {
        "global_mode" | "global_content" => git(&repo, &["config", "--unset", "core.filemode"]),
        "local_true" => git(&repo, &["config", "core.filemode", "true"]),
        _ => git(&repo, &["config", "core.filemode", "false"]),
    }
    let file = repo.join("README.md");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    if matches!(case.as_str(), "local_content" | "global_content" | "local_true") {
        std::fs::write(&file, "changed content\n").unwrap();
    }

    let vcs = GitVcs::default();
    let pinned = VcsReads::uncommitted_diff(&vcs, &repo).unwrap();
    let pinned_text = std::str::from_utf8(&pinned).unwrap();
    assert!(pinned_text.contains("old mode 100644\n"), "{case}: {pinned_text}");
    assert!(pinned_text.contains("new mode 100755\n"), "{case}: {pinned_text}");
    let stored = VcsReads::uncommitted_diff_as_stored(&vcs, &repo).unwrap();
    match case.as_str() {
        "local_mode" | "global_mode" | "nested" => assert_eq!(stored, Vec::<u8>::new(), "{case}"),
        "local_content" | "global_content" => {
            let text = std::str::from_utf8(&stored).unwrap();
            assert!(text.contains("-# fixture\n"), "{case}: {text}");
            assert!(text.contains("+changed content\n"), "{case}: {text}");
            assert!(!text.contains("old mode"), "{case}: {text}");
            assert!(!text.contains("new mode"), "{case}: {text}");
        }
        "local_true" => assert_eq!(stored, pinned, "{case}"),
        _ => panic!("unknown case {case}"),
    }
}

#[test]
fn uncommitted_diff_as_stored_follows_git_configuration() {
    let mut failures = Vec::new();
    for case in ["local_mode", "local_content", "global_mode", "global_content", "local_true", "nested"] {
        let tmp = TempDir::new("vcs-stored-diff");
        let global = tmp.join("global.conf");
        std::fs::write(&global, if case.starts_with("global_") { "[core]\n\tfilemode = false\n" } else { "" }).unwrap();
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "git_vcs_uncommitted_diff_as_stored::uncommitted_diff_as_stored_child", "--test-threads=1"])
            .env(CHILD_DIR, &tmp.path)
            .env(CHILD_CASE, case)
            .env("GIT_CONFIG_GLOBAL", &global)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        if !out.status.success() || !stdout.contains("1 passed") {
            failures.push(format!("{case}: {stdout}{}", String::from_utf8_lossy(&out.stderr)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
