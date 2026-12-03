//! `git_files_as_tree`: every file of a working copy written as one tree object, on a temporary index.
//! Its refusals before git runs are covered by git_files_as_tree_tests.rs; what git writes by
//! tests/vcs/git_vcs_tree_writes.rs (`files_as_tree_*`), a partial copy's cone among them.

use super::check_full_revision_id::check_full_revision_id;
use super::exclude_pathspec::exclude_pathspec;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::reply_tree_id::reply_tree_id;
use super::temp_index::TempIndex;
use super::{Exclude, GitEnvPolicy, Revision, VcsError};
use std::collections::HashSet;
use std::path::Path;

/// The tree of every file `dir`'s working copy holds that git does not ignore (tracked files, and untracked files
/// not ignored, as `add -A` takes them), starting from `base` so that paths a partial copy leaves out of its cone
/// keep `base`'s entries, with `excludes` left out while the files are taken, and answers its id. Refused before git
/// runs (Failed, no exit status): `base` not a full id ("not a revision id"), then the first exclude
/// `exclude_pathspec` refuses ("not a usable exclude: ..."). Then, all bounded under `policy` with `GIT_ENV_STORED`:
/// 1. `git -c diff.autoRefreshIndex=false rev-parse --show-prefix` in `dir`: any prefix but an empty one is
///    Failed("not the top of a working copy"), before anything is written, since `add -A -- .` from a sub-folder
///    would leave out the rest of the copy.
/// 2. On one fresh `TempIndex`, with its `GIT_INDEX_FILE` and `core.splitIndex=false`: `read-tree --end-of-options
///    <base>` with `GIT_LITERAL_PATHSPECS=1`; then `mark_outside_cone` with it, which on a partial copy marks
///    `base`'s entries outside the cone skip-worktree; then `add --sparse -A -- . <pathspecs>...`, one
///    `exclude_pathspec` per exclude, without that variable, since it would turn off the excludes' own magic; then
///    `write-tree` with it, read by `reply_tree_id` (one full id line, else Failed naming what came back).
///    `--sparse` lets the add take paths outside the cone: a file there on disk is taken as any other (new, or over
///    a marked entry), and a marked entry absent from disk keeps `base`'s value, never taken as deleted. On a full
///    copy nothing is marked and `--sparse` changes nothing. The excludes leave the add, so nothing under one is
///    read from disk or hashed. Every entry `base` holds under an excluded folder stays as `base` has it; a Path
///    leaves out only its own path, so `base`'s entries under a folder it replaced go, except, in a partial copy, a
///    marked entry outside the cone, which the add leaves and so keeps `base`'s value.
///
/// Only objects are written: no ref moves, and the working copy's own index is not used and its files are not
/// changed; the temporary index is removed on every return. git's own failure is Failed with its exit code and
/// words, Unavailable when git cannot run.
pub(crate) fn git_files_as_tree(
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    excludes: &[Exclude],
) -> Result<Revision, VcsError> {
    check_full_revision_id(base)?;
    let pathspecs = excludes.iter().map(exclude_pathspec).collect::<Result<Vec<_>, _>>()?;
    check_top(policy, dir)?;
    let temp = TempIndex::make()?;
    let add_env = [GIT_ENV_STORED.as_slice(), &temp.env()].concat();
    let env = [add_env.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    let run = |args: &[&str], env: &[(&str, Option<&str>)]| {
        git_run_with_input(dir, args, policy, env, None, GitLimit::Bounded)
    };
    reply_bytes(run(&["read-tree", "--end-of-options", &base.0], &env))?;
    mark_outside_cone(policy, dir, &env)?;
    let add = [&["add", "--sparse", "-A", "--", "."][..], &pathspecs.iter().map(String::as_str).collect::<Vec<_>>()]
        .concat();
    reply_bytes(run(&add, &add_env))?;
    reply_tree_id(run(&["write-tree"], &env))
}

/// Ok when `rev-parse --show-prefix` in `dir` prints no prefix (nothing, or one line feed): `dir` is its working
/// copy's top.
fn check_top(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-prefix"]].concat();
    let prefix = reply_bytes(git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?;
    match prefix.as_slice() {
        b"" | b"\n" => Ok(()),
        _ => Err(VcsError::Failed("not the top of a working copy".into())),
    }
}

/// Marks skip-worktree every entry of the index `env` names that lies outside `dir`'s cone, when `dir` is a partial
/// copy. `config --type=bool --get core.sparseCheckout` says whether it is ("true"; exit 1, git's answer for a key
/// that is not set, is not partial); a full copy stops there. Otherwise `ls-files -z` lists the entries,
/// `sparse-checkout check-rules -z` (given them on stdin) answers those the copy's sparse patterns take in, and
/// `update-index -z --skip-worktree --stdin` marks the rest, skipped when there are none. The cone is read from the
/// patterns, not from the copy's own index, so an entry of `base` that index does not hold is placed by the same
/// rule git's own add uses. Each run bounded, with `GIT_READ_CONFIG` before its subcommand.
fn mark_outside_cone(policy: GitEnvPolicy, dir: &Path, env: &[(&str, Option<&str>)]) -> Result<(), VcsError> {
    let run = |args: &[&str], input: Option<&[u8]>| {
        git_run_with_input(dir, &[GIT_READ_CONFIG.as_slice(), args].concat(), policy, env, input, GitLimit::Bounded)
    };
    let partial = match run(&["config", "--type=bool", "--get", "core.sparseCheckout"], None) {
        GitReply::Ok(out) => String::from_utf8_lossy(&out).trim() == "true",
        GitReply::Exit { status: Some(1), .. } => false,
        refused => return Err(reply_error(refused)),
    };
    if !partial {
        return Ok(());
    }
    let entries = reply_bytes(run(&["ls-files", "-z"], None))?;
    let inside = reply_bytes(run(&["sparse-checkout", "check-rules", "-z"], Some(&entries)))?;
    let inside: HashSet<&[u8]> = inside.split(|byte| *byte == 0).collect();
    let outside: Vec<u8> = entries
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty() && !inside.contains(path))
        .flat_map(|path| [path, b"\0"])
        .flatten()
        .copied()
        .collect();
    if outside.is_empty() {
        return Ok(());
    }
    reply_bytes(run(&["update-index", "-z", "--skip-worktree", "--stdin"], Some(&outside))).map(drop)
}
