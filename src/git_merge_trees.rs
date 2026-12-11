//! `git_merge_trees`: two commits merged into a tree object by `git merge-tree`; no ref moves, no index or file
//! touched. Its refusals before git runs are covered by git_merge_trees_tests.rs; what git writes by
//! tests/vcs/git_vcs_tree_writes.rs (`merge_trees_uses_base_and_attributes_without_touching_checkout`).

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_output::git_run_output;
use super::read_merge_tree::read_merge_tree;
use super::run_failure::run_failure;
use super::{GitEnvPolicy, MergeOutcome, Revision, VcsError};
use std::path::Path;

/// Merges `theirs` into `ours` and answers the merged tree, Clean or Conflicted with each conflicted path
/// (`read_merge_tree`). Refused before git runs (Failed("not a revision id"), no exit status): `ours`, `theirs`,
/// `base` when given or `attributes_from` that `check_full_revision_id` refuses. One bounded run under `policy` of
/// `git --attr-source=<attributes_from> merge-tree --write-tree -z --name-only [--merge-base=<base>] --end-of-options
/// <ours> <theirs>` with `GIT_ENV_STORED`, so merge attributes (`merge=union`) come from `attributes_from`'s tree,
/// not the working copy, and without `base` git finds the merge base itself. It is a write of objects only: git
/// writes the merged blobs and trees to the store and moves no ref, index or file. Through `git_run_output`, since git
/// answers a conflict on stdout with exit 1; Unavailable when there is no git, Failed when git cannot be started or
/// its wait failed (git is then stopped).
pub(crate) fn git_merge_trees(
    policy: GitEnvPolicy,
    dir: &Path,
    ours: &Revision,
    theirs: &Revision,
    base: Option<&Revision>,
    attributes_from: &Revision,
) -> Result<MergeOutcome, VcsError> {
    [ours, theirs].into_iter().chain(base).chain([attributes_from]).try_for_each(check_full_revision_id)?;
    let attr_source = format!("--attr-source={}", attributes_from.0);
    let merge_base = base.map(|base| format!("--merge-base={}", base.0));
    let mut args = vec![attr_source.as_str(), "merge-tree", "--write-tree", "-z", "--name-only"];
    args.extend(merge_base.as_deref());
    args.extend(["--end-of-options", ours.0.as_str(), theirs.0.as_str()]);
    let output = git_run_output(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded)?;
    read_merge_tree(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))
}
