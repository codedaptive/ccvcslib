use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static GIT: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Returns the first `git` in an absolute `PATH` entry that resolves through links to a regular file.
/// On Unix the file must also have at least one execute bit set. The path is kept while it meets
/// these conditions. Otherwise `PATH` is searched again, returning `None` if no candidate qualifies.
pub fn git_program() -> Option<PathBuf> {
    let mut kept = GIT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if !kept.as_deref().is_some_and(counts) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let exts = std::env::var_os("PATHEXT");
        *kept = git_on_path(&path, exts.as_deref());
    }
    kept.clone()
}

fn counts(candidate: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(candidate) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    metadata.is_file()
}

pub(crate) fn git_on_path(path: &OsStr, pathext: Option<&OsStr>) -> Option<PathBuf> {
    let names = git_names(pathext);
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| counts(candidate))
}

pub(super) fn git_names(pathext: Option<&OsStr>) -> Vec<OsString> {
    if !cfg!(windows) {
        return vec![OsString::from("git")];
    }
    let mut names: Vec<_> = pathext.unwrap_or_default().to_string_lossy()
        .split(';')
        .filter(|e| !e.is_empty())
        .map(|e| OsString::from(format!("git{}", e.to_ascii_lowercase())))
        .collect();
    if names.is_empty() {
        names.push(OsString::from("git.exe"));
    }
    names
}
