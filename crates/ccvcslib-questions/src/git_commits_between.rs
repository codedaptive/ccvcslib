//! `git_commits_between`: the commits one commit reaches and another does not, parents first.

use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::parse_revision_lines;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-list --topo-order --reverse --end-of-options <tip> ^<base>` in `dir`, read by `parse_revision_lines`: every
/// commit `tip` reaches and `base` does not, each parent before its children; empty when `base` is or holds `tip`. Both
/// must be full ids (`is_full_revision_id`), else Failed("not a revision id") before git runs. An unknown commit is
/// git's own failure (exit 128), Failed with its code. Bounded, with `GIT_READ_CONFIG`
/// (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`, so the walk follows
/// the stored parents.
pub fn git_commits_between(
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    tip: &Revision,
) -> Result<Vec<Revision>, VcsError> {
    check_full_revision_id(base)?;
    check_full_revision_id(tip)?;
    let exclude = format!("^{}", base.0);
    let command = ["rev-list", "--topo-order", "--reverse", "--end-of-options", &tip.0, &exclude];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    parse_revision_lines(&reply_text(reply)?)
}
