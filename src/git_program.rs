//! `git_program`: the git the crate runs, found on the absolute entries of `PATH` only.
//!
//! A bare `Command::new("git")` lets the operating system search `PATH` itself, empty and relative entries included,
//! so a program named git in the working folder (often inside the repository being read) would run. This looks at
//! absolute entries only, keeps what it found while that file exists, and the crate spawns that path.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static GIT: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The git program this process runs: the first `git` file found in an absolute `PATH` entry. The answer is kept and
/// reused while the file it names still exists; when no git was found, or the kept file is gone (a test's temporary
/// folder removed, git uninstalled), `PATH` is read again on the next call (Orc-Temperare #18442). None when there is
/// none; every git question is then Unavailable.
pub(crate) fn git_program() -> Option<PathBuf> {
    let mut kept = GIT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if !kept.as_deref().is_some_and(Path::is_file) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let exts = std::env::var_os("PATHEXT");
        *kept = git_on_path(&path, exts.as_deref());
    }
    kept.clone()
}

/// The first `git` file in the absolute entries of `path` (a `PATH` value), in order; empty and relative entries are
/// skipped. On Windows each entry is tried with the extensions in `pathext` (`PATHEXT`, default `.EXE`), on other
/// systems with the bare name only.
pub(crate) fn git_on_path(path: &OsStr, pathext: Option<&OsStr>) -> Option<PathBuf> {
    let names = git_names(pathext);
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| candidate.is_file())
}

/// The file names git may have: `git` off Windows; on Windows `git` with each `PATHEXT` extension.
fn git_names(pathext: Option<&OsStr>) -> Vec<OsString> {
    if !cfg!(windows) {
        return vec![OsString::from("git")];
    }
    let exts = pathext.map(|e| e.to_string_lossy().into_owned()).unwrap_or_else(|| ".EXE".to_string());
    exts.split(';').filter(|e| !e.is_empty()).map(|e| OsString::from(format!("git{}", e.to_ascii_lowercase()))).collect()
}
