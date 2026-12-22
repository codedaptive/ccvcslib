//! Test-only fixtures for the integration tests: a temporary directory removed on drop (the crate's own
//! src/test_temp_dir.rs, included by path) and real git repositories inside it. Real
//! `git` because the answers under test are defined by what git answers. Several small helpers in one test-only file
//! on purpose (the charter's line-count clause leaves out test files and test-support fixtures; test fixtures
//! stay together).


use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[path = "../../src/test_temp_dir.rs"]
mod test_temp_dir;

pub use test_temp_dir::TempDir;

/// Runs git in `cwd` with a fixed identity and no signing, so a commit never depends on the developer's config.
/// Git's automatic maintenance and gc are off for these commands, so no background `maintenance run --auto` holds a
/// lock or repacks.
/// The repository-redirecting variables are removed so an inherited GIT_DIR cannot point it elsewhere.
pub fn git(cwd: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
        ])
        .args(args)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed in {}", cwd.display());
}

/// Writes into `repo`'s own config what every test repository needs whatever the machine's config holds, so the
/// library's own git runs there see it too: no automatic maintenance or gc (no background `maintenance run --auto`
/// holds a lock or repacks), an identity and no signing (a runner may have no global identity), and no line-ending
/// conversion (a Windows runner's system config sets core.autocrlf=true). A test that needs one of these keys
/// otherwise sets it after this.
pub fn own_config(repo: &Path) {
    for (key, value) in [
        ("maintenance.auto", "false"),
        ("gc.auto", "0"),
        ("user.name", "t"),
        ("user.email", "t@t"),
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
    ] {
        git(repo, &["config", key, value]);
    }
}

/// A git repository at `dir` with one commit holding `src/deep/sub/leaf.ts` and `README.md`.
pub fn init_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir.join("src/deep/sub")).expect("mkdir");
    std::fs::write(dir.join("README.md"), "# fixture\n").expect("write");
    std::fs::write(dir.join("src/deep/sub/leaf.ts"), "export const leaf = 1;\n").expect("write");
    git(dir, &["init", "-q"]);
    own_config(dir);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "init"]);
    dir.to_path_buf()
}

/// A linked worktree of `repo` at `at`, on a new branch named after the directory.
pub fn add_worktree(repo: &Path, at: &Path) {
    let branch = at
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("wt")
        .to_string();
    git(
        repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            at.to_str().expect("utf-8 path"),
        ],
    );
}

pub fn with_remote(tmp: &TempDir) -> (PathBuf, PathBuf) {
    let repo = init_repo(&tmp.join("repo"));
    let bare = tmp.join("remote.git");
    fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    crate::test_repo::own_config(&bare);
    git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    (repo, bare)
}

pub fn hook(path: &Path, script: &str) {
    fs::write(path, script).unwrap();
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}
