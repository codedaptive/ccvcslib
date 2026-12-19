// codechi:test zit
//! No git hook runs in a repository the crate makes, stages or commits in with commit_index, even one the user's
//! global config names (Orc-Temperare #18433, #18442 wording); commit_with_hooks runs the repository's hooks by
//! design. Its own test binary: it points `GIT_CONFIG_GLOBAL` at a file for the whole process, which the vcs
//! binary's parallel tests must not see.

#[cfg(unix)]
use ccvcslib::{GitVcs, Vcs};
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::PathBuf;

#[cfg(unix)]
#[test]
fn a_global_hooks_path_runs_no_hook_in_make_repository_stage_all_or_commit_index() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("ccvcslib-global-hooks-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let hooks = root.join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    let marker = root.join("ran.txt");
    for name in ["reference-transaction", "post-index-change", "pre-commit", "commit-msg", "post-commit"] {
        let file = hooks.join(name);
        fs::write(&file, format!("#!/bin/sh\necho {name} >> '{}'\nexit 1\n", marker.display())).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let config = root.join("gitconfig");
    fs::write(&config, format!("[core]\n\thooksPath = {}\n", hooks.display())).unwrap();
    std::env::set_var("GIT_CONFIG_GLOBAL", &config);

    let repo: PathBuf = root.join("repo");
    fs::create_dir_all(&repo).unwrap();
    let vcs = GitVcs::default();
    assert_eq!(vcs.make_repository(&repo), Ok(()));
    fs::write(repo.join("a.txt"), "a").unwrap();
    assert_eq!(vcs.stage_all(&repo), Ok(()));
    vcs.commit_index(&repo, "Tao Baseline", "tao@example.invalid", "baseline").unwrap();

    assert!(!marker.exists(), "a hook ran: {}", fs::read_to_string(&marker).unwrap_or_default());
    let _ = fs::remove_dir_all(&root);
}
