// codechi:test zit
//! Unit tests of `git_on_path`: which `PATH` entries it looks in.

use super::git_program::git_on_path;
use super::test_temp_dir::TempDir;
use std::ffi::OsString;

fn exe(dir: &std::path::Path) -> std::path::PathBuf {
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, b"").unwrap();
    file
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
    let here = std::env::current_dir().unwrap();
    std::env::set_current_dir(&tmp.path).unwrap();
    let found = git_on_path(&OsString::from("rel"), None);
    std::env::set_current_dir(here).unwrap();
    assert_eq!(found, None);
}
