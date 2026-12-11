//! `git_make_empty_working_copy`: question 64, a new working copy of a repository at one revision with no files
//! written. Its answers before git runs are covered by git_make_empty_working_copy_tests.rs; what git makes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::check_full_ref_name::check_full_ref_name;
use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::locks_left_after::locks_left_after;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::{Path, PathBuf};

/// Makes a new working copy of `dir`'s repository at `into`, at `revision`, on the new branch `branch` or detached,
/// with no file written. Before anything runs: `revision` refused by `check_full_revision_id` (Failed("not a
/// revision id")); `branch` refused by `check_full_ref_name`, then Failed("not a branch ref") unless it is
/// `refs/heads/` followed by a short name that is non-empty and does not start with `-` (git's `-b` takes the short
/// name); `into` made absolute with `std::path::absolute` (relative to the process's current folder), then
/// Failed("into already exists") when anything is there (a dangling link included) and Failed("into's parent does
/// not exist") when its parent is not a folder. Then one run in `dir` with no time limit and `GIT_ENV_STORED`:
/// `worktree add --no-checkout -b <short> -- <into> <revision>`, or `--detach` in place of `-b <short>`. The copy
/// holds only its `.git` file and no index file, as git leaves it: its paths can be chosen (66) or filled (65)
/// before any file is written. git's refusal (an existing branch is exit 255) is Failed with its exit code and words,
/// Unavailable when there is no git; Failed too when git cannot be started.
/// Lock paths: after the refusals, an armed call makes one lock read (`git_run_lock_paths`) naming `<common>/refs/heads/<short>.lock` with
/// a branch, the new worktree's `<common>/worktrees/<name>/HEAD.lock` (`<name>` the final component of `into`) and
/// `<common>/packed-refs.lock`, named by `locks_left_after` around the `worktree add` run. When git names the worktree
/// otherwise (a `worktrees/<name>` folder already exists, or the name needs sanitising), the HEAD lock it takes is
/// not that path, so it is never named.
pub(crate) fn git_make_empty_working_copy(
    policy: GitEnvPolicy,
    dir: &Path,
    into: &Path,
    revision: &Revision,
    branch: Option<&str>,
) -> Result<(), VcsError> {
    check_full_revision_id(revision)?;
    let short = branch.map(short_branch_name).transpose()?;
    let into = usable_into(into)?;
    // git takes its arguments as text; a lossy `into` would make a different folder than the one asked for.
    let Some(target) = into.to_str() else {
        return Err(VcsError::Failed(format!("{} is not valid UTF-8", into.display()).into()));
    };
    let on_branch = match short {
        Some(short) => vec!["-b", short],
        None => vec!["--detach"],
    };
    let args = [&["worktree", "add", "--no-checkout"], on_branch.as_slice(), &["--", target, &revision.0]].concat();
    let locks = git_run_lock_paths(policy, dir, false, &lock_refs(short, &into), false, false)?;
    let run = || git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    reply_bytes(locks_left_after(&locks, run)).map(drop)
}

/// The refs whose locks the `worktree add` takes: the branch's, and the new worktree's HEAD. That HEAD is written in
/// the caller's repository at `<common>/worktrees/<name>/HEAD`; given as the ref name `worktrees/<name>/HEAD`, which
/// is not a per-worktree prefix, `ref_lock_paths` places its lock under the common folder, exactly that path.
fn lock_refs(short: Option<&str>, into: &Path) -> Vec<String> {
    let branch = short.map(|short| format!("refs/heads/{short}"));
    let head = into.file_name().map(|name| format!("worktrees/{}/HEAD", name.to_string_lossy()));
    branch.into_iter().chain(head).collect()
}

/// The short name of the branch ref `branch`, or the refusal of a ref that is not one.
fn short_branch_name(branch: &str) -> Result<&str, VcsError> {
    check_full_ref_name(branch)?;
    match branch.strip_prefix("refs/heads/") {
        Some(short) if !short.is_empty() && !short.starts_with('-') => Ok(short),
        _ => Err(VcsError::Failed("not a branch ref".into())),
    }
}

/// `into` made absolute, or the refusal of one that exists or has no folder to be made in.
fn usable_into(into: &Path) -> Result<PathBuf, VcsError> {
    let into = std::path::absolute(into).map_err(|err| VcsError::Failed(format!("{}: {err}", into.display()).into()))?;
    if into.symlink_metadata().is_ok() {
        return Err(VcsError::Failed("into already exists".into()));
    }
    if !into.parent().is_some_and(Path::is_dir) {
        return Err(VcsError::Failed("into's parent does not exist".into()));
    }
    Ok(into)
}
