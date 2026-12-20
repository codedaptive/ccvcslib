//! `stop_test_repo`: the empty repository the stop ZITs run their hook in, on macOS, Linux and Windows alike.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

/// Makes `dir` and an empty repository in it, with the variables that would point git at another repository removed.
#[doc(hidden)]
pub fn stop_test_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git init failed in {}", dir.display());
}
