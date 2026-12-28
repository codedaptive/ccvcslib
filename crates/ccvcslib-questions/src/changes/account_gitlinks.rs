use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitRun};
use ccvcslib_text::{escaped_bytes, parse_staged_entries, path_from_bytes};
use std::path::{Path, PathBuf};

pub(crate) fn account_gitlinks(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    prefix: &[u8],
    recursive: &[(PathBuf, bool, bool)],
) -> Result<(), VcsError> {
    let current = prefix.strip_suffix(b"/").unwrap_or(prefix);
    let folder = if current.is_empty() { dir.to_owned() } else { dir.join(path_from_bytes(current)?) };
    let plain = read_listing(run, policy, &folder, current, &["ls-files", "-z", "-s", "-t"])?;
    for (path, link, _) in parse_staged_entries(&plain)? {
        if !link {
            continue;
        }
        let full = [prefix, path.as_os_str().as_encoded_bytes()].concat();
        if recursive.iter().any(|(p, link, _)| *link && p.as_os_str().as_encoded_bytes() == full) {
            continue;
        }
        let child = [full.as_slice(), b"/"].concat();
        if !recursive.iter().any(|(p, _, _)| p.as_os_str().as_encoded_bytes().starts_with(&child)) {
            require_empty_index(run, files, policy, &dir.join(path_from_bytes(&full)?), &full)?;
        }
        account_gitlinks(run, files, policy, dir, &child, recursive)?;
    }
    Ok(())
}

fn require_empty_index(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    folder: &Path,
    full: &[u8],
) -> Result<(), VcsError> {
    let top = read_listing(run, policy, folder, full, &["rev-parse", "--show-toplevel"])?;
    let path = path_from_bytes(top.strip_suffix(b"\n").unwrap_or(&top)).map_err(|_| not_listed(full))?;
    let canonical = |path: &Path| files.canonical(path).map_err(|_| not_listed(full));
    if canonical(&path)?.as_os_str().as_encoded_bytes() != canonical(folder)?.as_os_str().as_encoded_bytes()
        || !read_listing(run, policy, folder, full, &["ls-files", "-z"])?.is_empty()
    {
        return Err(not_listed(full));
    }
    Ok(())
}

fn read_listing(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    folder: &Path,
    full: &[u8],
    args: &[&str],
) -> Result<Vec<u8>, VcsError> {
    run.reply(&read_request(folder, args, policy)).and_then(reply_bytes).map_err(|error| match error {
        VcsError::NotAWorkingCopy | VcsError::Failed(_) if !full.is_empty() => not_listed(full),
        other => other,
    })
}

fn not_listed(full: &[u8]) -> VcsError {
    VcsError::Failed(format!("submodule not listed: {}", escaped_bytes(full)).into())
}
