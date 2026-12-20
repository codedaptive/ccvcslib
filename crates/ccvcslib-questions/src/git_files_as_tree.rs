//! `git_files_as_tree`: every file of a working copy written as one tree object, on a temporary index.
//! Its refusals before git runs are covered by git_files_as_tree_tests.rs; what git writes by
//! tests/vcs/git_vcs_tree_writes.rs (`files_as_tree_*`), a partial copy's cone among them.

use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::exclude_pathspec;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_git_run::is_partial_copy;
use ccvcslib_git_run::mark_outside_cone;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_git_run::reply_tree_id;
use ccvcslib_git_run::TempIndex;
use ccvcslib_data::{Exclude, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub fn git_files_as_tree(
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
    let run = |args: &[&str], env: &[(&str, Option<&str>)], limit| {
        git_run_with_input(dir, args, policy, env, None, limit)
    };
    reply_bytes(run(&["read-tree", "--end-of-options", &base.0], &env, GitLimit::BoundedWrite))?;
    if is_partial_copy(policy, dir, &env, &[], GitLimit::Bounded)? {
        mark_outside_cone(policy, dir, &env, &[], GitLimit::Bounded, false)?;
    }
    let add = [&["add", "--sparse", "-A", "--", "."][..], &pathspecs.iter().map(String::as_str).collect::<Vec<_>>()]
        .concat();
    reply_bytes(run(&add, &add_env, GitLimit::Unlimited))?;
    reply_tree_id(run(&["write-tree"], &env, GitLimit::BoundedWrite))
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
