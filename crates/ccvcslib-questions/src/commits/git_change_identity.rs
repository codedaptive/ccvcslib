use ccvcslib_run_api::GitRun;
use crate::git_request;
use crate::fixed_diff_request;
use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_text::parse_patch_id;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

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

/// Two bounded runs in `dir`. First `fixed_diff_request` with `DIFF_FLAGS <commit>` and `GIT_ATTR_SOURCE=<commit>`
/// (attributes from the commit's tree, not the working copy; git 2.40 or later, which this does not check), read with
/// `reply_bytes`; an empty patch is None and the second run is skipped. Then `git patch-id --stable` with the patch on
/// stdin, read by `parse_patch_id`; it runs through `GitRun::reply` because patch-id reads only its stdin and
/// `patchid.*` config, which `--stable` overrides, so the diff settings have nothing to fix there; it gets
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`, as
/// the diff run does through `fixed_diff_request`. `commit` must be a full id (`is_full_revision_id`), else Failed("not
/// a revision id") before git runs. An unknown commit is git's own failure (exit 128), Failed with its code.
pub fn git_change_identity(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    commit: &Revision,
) -> Result<Option<String>, VcsError> {
    check_full_revision_id(commit)?;
    let args = [DIFF_FLAGS.as_slice(), &[commit.0.as_str()]].concat();
    let patch =
        reply_bytes(run.reply(&fixed_diff_request(dir, &args, policy, &[("GIT_ATTR_SOURCE", Some(commit.0.as_str()))], None))?)?;
    if patch.is_empty() {
        return Ok(None);
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["patch-id", "--stable"]].concat();
    let reply = run.reply(&git_request(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), Some(&patch), GitLimit::Bounded))?;
    parse_patch_id(&reply_text(reply)?)
}
