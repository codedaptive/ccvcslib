use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitRun};
use ccvcslib_text::{parse_staged_entries, path_from_bytes};
use std::path::{Path, PathBuf};

pub(crate) fn account_gitlinks(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    prefix: &[u8],
    recursive: &[(PathBuf, bool, bool)],
) -> Result<(), VcsError> {
    let folder = match prefix.strip_suffix(b"/") {
        Some(path) => dir.join(path_from_bytes(path)?),
        None => dir.to_owned(),
    };
    let request = read_request(&folder, &["ls-files", "-z", "-s", "-t"], policy);
    for (path, link, _) in parse_staged_entries(&reply_bytes(run.reply(&request)?)?)? {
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
    let missing = || VcsError::Failed(format!("submodule not listed: {}", String::from_utf8_lossy(full)).into());
    let read = |args: &[&str]| {
        run.reply(&read_request(folder, args, policy)).and_then(reply_bytes).map_err(|error| match error {
            VcsError::NotAWorkingCopy | VcsError::Failed(_) => missing(),
            other => other,
        })
    };
    let top = read(&["rev-parse", "--show-toplevel"])?;
    let line = top.strip_suffix(b"\n").unwrap_or(&top);
    let line = if cfg!(windows) { line.strip_suffix(b"\r").unwrap_or(line) } else { line };
    if line != files.absolute(folder).map_err(|_| missing())?.as_os_str().as_encoded_bytes()
        || !read(&["ls-files", "-z"])?.is_empty()
    {
        return Err(missing());
    }
    Ok(())
}
