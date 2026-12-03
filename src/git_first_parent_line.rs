//! `git_first_parent_line`: the commits on one commit's first-parent line that another cannot reach.

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_revision_lines::parse_revision_lines;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-list --first-parent --reverse --end-of-options <tip> ^<base>` in `dir`, read by `parse_revision_lines`: the
/// commits on `tip`'s first-parent line that `base` cannot reach, oldest first; empty when `base` is or holds `tip`,
/// and an answer too when `base` is not an ancestor. `--first-parent` limits only the walk from `tip`: git walks
/// `^<base>` through every parent (that is what `--exclude-first-parent-only`, not passed, would change), so a commit
/// `base` reaches through a second parent is left out. Both must be full ids (`is_full_revision_id`), else Failed("not
/// a revision id") before git runs. An unknown commit is git's own failure (exit 128), Failed with its code. Bounded,
/// with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and
/// `GIT_READ_ENV`, so the walk
/// follows the stored parents.
pub(crate) fn git_first_parent_line(
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    tip: &Revision,
) -> Result<Vec<Revision>, VcsError> {
    check_full_revision_id(base)?;
    check_full_revision_id(tip)?;
    let exclude = format!("^{}", base.0);
    let command = ["rev-list", "--first-parent", "--reverse", "--end-of-options", &tip.0, &exclude];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    parse_revision_lines(&reply_text(reply)?)
}
