use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitFiles, GitLimit, GitRequest, GitRun, reply_bytes};
use ccvcslib_text::{GIT_READ_CONFIG, path_from_bytes};
use std::collections::HashSet;
use std::path::Path;

#[expect(clippy::too_many_arguments, reason = "Run and file interfaces supplement the sparse index options")]
pub(crate) fn mark_outside_cone(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    top: &Path,
    env: &[(&str, Option<&str>)],
    config: &[&str],
    limit: GitLimit,
    only_absent: bool,
) -> Result<Vec<u8>, VcsError> {
    let invoke = |args: &[&str], input: Option<&[u8]>, limit| {
        run.reply(&GitRequest::new(top, &[config, GIT_READ_CONFIG.as_slice(), args].concat(), policy, env, input, limit))
    };
    let entries = reply_bytes(invoke(&["ls-files", "-z"], None, limit)?)?;
    let inside = reply_bytes(invoke(&["sparse-checkout", "check-rules", "-z"], Some(&entries), limit)?)?;
    let inside: HashSet<&[u8]> = inside.split(|byte| *byte == 0).collect();
    let mut marked = Vec::new();
    for path in entries.split(|byte| *byte == 0).filter(|path| !path.is_empty() && !inside.contains(path)) {
        if only_absent && on_disk(files, &top.join(path_from_bytes(path)?))? {
            continue;
        }
        marked.extend_from_slice(path);
        marked.push(0);
    }
    if marked.is_empty() {
        return Ok(marked);
    }
    let write_limit = if limit == GitLimit::Bounded { GitLimit::BoundedWrite } else { limit };
    reply_bytes(invoke(&["update-index", "-z", "--skip-worktree", "--stdin"], Some(&marked), write_limit)?)?;
    Ok(marked)
}

fn on_disk(files: &impl GitFiles, path: &Path) -> Result<bool, VcsError> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    match files.kind(path, false) {
        Ok(_) => Ok(true),
        Err(error) if matches!(error.kind(), NotFound | NotADirectory) => Ok(false),
        Err(error) => Err(ccvcslib_text::cannot_read(path, error)),
    }
}
