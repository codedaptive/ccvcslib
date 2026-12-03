//! `git_change_identity`: the stable patch id of one commit's change against its first parent.

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_fixed_diff::git_run_fixed_diff;
use super::git_run_with_input::git_run_with_input;
use super::parse_patch_id::parse_patch_id;
use super::reply_bytes::reply_bytes;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// The diff-tree flags that fix the patch text: first parent only (a root against the empty tree), no colour, no
/// external diff or textconv, no renames, fixed prefixes, algorithm, heuristic and context, submodules always shown
/// as short lines, full blob ids.
const DIFF_FLAGS: [&str; 18] = [
    "diff-tree",
    "-p",
    "--root",
    "--diff-merges=first-parent",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--no-renames",
    "--no-relative",
    "--src-prefix=a/",
    "--dst-prefix=b/",
    "--diff-algorithm=myers",
    "--indent-heuristic",
    "--unified=3",
    "--ignore-submodules=none",
    "--submodule=short",
    "--full-index",
    "--end-of-options",
];

/// Two bounded runs in `dir`. First `git_run_fixed_diff` with `DIFF_FLAGS <commit>` and `GIT_ATTR_SOURCE=<commit>`
/// (attributes from the commit's tree, not the working copy; git 2.40 or later, which this does not check), read with
/// `reply_bytes`; an empty patch is None and the second run is skipped. Then `git patch-id --stable` with the patch on
/// stdin, read by `parse_patch_id`; it runs through `git_run_with_input` because patch-id reads only its stdin and
/// `patchid.*` config, which `--stable` overrides, so the diff settings have nothing to fix there; it gets
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`, as
/// the diff run does through `git_run_fixed_diff`. `commit` must be a full id (`is_full_revision_id`), else Failed("not
/// a revision id") before git runs. An unknown commit is git's own failure (exit 128), Failed with its code.
pub(crate) fn git_change_identity(
    policy: GitEnvPolicy,
    dir: &Path,
    commit: &Revision,
) -> Result<Option<String>, VcsError> {
    check_full_revision_id(commit)?;
    let args = [DIFF_FLAGS.as_slice(), &[commit.0.as_str()]].concat();
    let patch =
        reply_bytes(git_run_fixed_diff(dir, &args, policy, &[("GIT_ATTR_SOURCE", Some(commit.0.as_str()))], None))?;
    if patch.is_empty() {
        return Ok(None);
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["patch-id", "--stable"]].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), Some(&patch), GitLimit::Bounded);
    parse_patch_id(&reply_text(reply)?)
}
