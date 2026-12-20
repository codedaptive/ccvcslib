use ccvcslib_run_api::{reply_bytes, GitFiles, GitLimit, GitRun, PathKind};
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_text::check_full_ref_name;
use ccvcslib_text::check_full_revision_id;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::{Path, PathBuf};

pub fn git_make_empty_working_copy(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    into: &Path,
    revision: &Revision,
    branch: Option<&str>,
) -> Result<(), VcsError> {
    check_full_revision_id(revision)?;
    let short = branch.map(short_branch_name).transpose()?;
    let into = usable_into(files, into)?;
    let Some(target) = into.to_str() else {
        return Err(VcsError::Failed(format!("{} is not valid UTF-8", into.display()).into()));
    };
    let on_branch = match short {
        Some(short) => vec!["-b", short],
        None => vec!["--detach"],
    };
    let args = [&["worktree", "add", "--no-checkout"], on_branch.as_slice(), &["--", target, &revision.0]].concat();
    let refs = lock_refs(short, &into);
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, false, &refs, false, false, false))?;
    let request = crate::git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    reply_bytes(run.locks_left_after(&locks, || run.reply(&request)).0?).map(drop)
}

fn lock_refs(short: Option<&str>, into: &Path) -> Vec<String> {
    let branch = short.map(|short| format!("refs/heads/{short}"));
    let head = into.file_name().map(|name| format!("worktrees/{}/HEAD", name.to_string_lossy()));
    branch.into_iter().chain(head).collect()
}

fn short_branch_name(branch: &str) -> Result<&str, VcsError> {
    check_full_ref_name(branch)?;
    match branch.strip_prefix("refs/heads/") {
        Some(short) if !short.is_empty() && !short.starts_with('-') => Ok(short),
        _ => Err(VcsError::Failed("not a branch ref".into())),
    }
}

fn usable_into(files: &impl GitFiles, into: &Path) -> Result<PathBuf, VcsError> {
    let into = files.absolute(into).map_err(|err| VcsError::Failed(format!("{}: {err}", into.display()).into()))?;
    if files.kind(&into, false).is_ok() {
        return Err(VcsError::Failed("into already exists".into()));
    }
    if !into.parent().is_some_and(|p| matches!(files.kind(p, true), Ok(PathKind::Folder))) {
        return Err(VcsError::Failed("into's parent does not exist".into()));
    }
    Ok(into)
}
