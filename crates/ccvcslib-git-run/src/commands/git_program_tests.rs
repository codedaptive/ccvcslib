// codechi:test zit
use crate::{git_on_path, git_program};
use crate::TempDir;
use std::ffi::OsString;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

fn exe(dir: &std::path::Path) -> std::path::PathBuf {
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, b"").unwrap();
    #[cfg(unix)]
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    file
}

#[cfg(unix)]
#[test]
fn skips_git_without_an_execute_bit() {
    let tmp = TempDir::new("git-not-executable");
    let first = exe(&tmp.join("first"));
    std::fs::set_permissions(first, std::fs::Permissions::from_mode(0o644)).unwrap();
    let second = exe(&tmp.join("second"));
    let path = std::env::join_paths([tmp.join("first"), tmp.join("second")]).unwrap();
    assert_eq!(git_on_path(&path, None), Some(second));
}

#[cfg(unix)]
#[test]
fn returns_the_link_to_an_executable_git() {
    let tmp = TempDir::new("git-symlink");
    let first = tmp.join("first");
    std::fs::create_dir(&first).unwrap();
    std::os::unix::fs::symlink(exe(&tmp.join("target")), first.join("git")).unwrap();
    assert_eq!(git_on_path(first.as_os_str(), None), Some(first.join("git")));
}

#[cfg(windows)]
#[test]
fn pathext_without_extensions_defaults_to_exe() {
    for value in ["", ";;"] {
        let names = super::git_program::git_names(Some(std::ffi::OsStr::new(value)));
        assert_eq!(names, [OsString::from("git.exe")], "PATHEXT={value:?}");
    }
}

#[test]
fn skips_empty_and_relative_entries_and_takes_the_first_absolute_one() {
    let tmp = TempDir::new("git-on-path");
    let first = exe(&tmp.join("first"));
    exe(&tmp.join("second"));
    let sep = if cfg!(windows) { ";" } else { ":" };
    let path = OsString::from(format!(
        "{sep}relative{sep}.{sep}{}{sep}{}",
        tmp.join("first").display(),
        tmp.join("second").display()
    ));
    assert_eq!(git_on_path(&path, None), Some(first));
}

#[test]
fn a_git_only_in_a_relative_entry_is_not_found() {
    let tmp = TempDir::new("git-relative-only");
    exe(&tmp.join("rel"));
    run_child(Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "commands::git_program_tests::child_relative_entry"])
        .current_dir(&tmp.path)
        .env("CCVCSLIB_GIT_RELATIVE_CHILD", "1"));
}

#[test]
fn child_relative_entry() {
    if std::env::var_os("CCVCSLIB_GIT_RELATIVE_CHILD").is_none() {
        return;
    }
    assert_eq!(git_on_path(&OsString::from("rel"), None), None);
}

#[test]
fn git_program_searches_path_again_when_the_kept_file_is_gone() {
    let tmp = TempDir::new("git-cache");
    exe(&tmp.join("first"));
    exe(&tmp.join("second"));
    exe(&tmp.join("third"));
    let path = std::env::join_paths([tmp.join("first"), tmp.join("second"), tmp.join("third")]).unwrap();
    run_child(Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "commands::git_program_tests::child_git_program_searches_path_again"])
        .env("CCVCSLIB_GIT_PROGRAM_CACHE_CHILD", &tmp.path)
        .env("PATH", path)
        .env("PATHEXT", ".EXE"));
}

fn run_child(command: &mut Command) {
    let out = command.arg("--test-threads=1").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[test]
fn child_git_program_searches_path_again() {
    let Some(root) = std::env::var_os("CCVCSLIB_GIT_PROGRAM_CACHE_CHILD") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    let first = root.join("first").join(name);
    assert_eq!(git_program(), Some(first.clone()));
    #[cfg(unix)]
    std::fs::set_permissions(first, std::fs::Permissions::from_mode(0o644)).unwrap();
    #[cfg(windows)]
    std::fs::remove_file(first).unwrap();
    let second = root.join("second").join(name);
    assert_eq!(git_program(), Some(second.clone()));
    std::fs::remove_file(second).unwrap();
    assert_eq!(git_program(), Some(root.join("third").join(name)));
}
