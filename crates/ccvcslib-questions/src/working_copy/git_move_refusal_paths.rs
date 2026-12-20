//! `git_move_refusal_paths`: every path in the way of a working copy's move that git refused.
//!
//! No sibling unit tests: nothing is refused before its runs and what it lists is what git reads; its ZIT is
//! `move_working_copy_moves_or_reports_every_blocker` in `tests/vcs/git_vcs_working_copy_writes.rs`.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::paths_in_the_way;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Every path that stops `dir`'s working copy moving from tree `from` to tree `to`, from the top of the working
/// copy, sorted, no repeats, always holding `named` (the path git's refusal names): `paths_in_the_way` of three reads,
/// each with `GIT_READ_CONFIG`, `GIT_ENV_STORED` and no time limit. `diff --name-only -z --no-renames
/// --end-of-options <from> <to> --` gives the paths the move changes; `diff-index --cached --name-only -z
/// --end-of-options <from> --` the index entries that differ from `from`; and `ls-files -z -t -m -d -o
/// --exclude-standard --full-name -- :/` the files changed or deleted against the index and the untracked files not
/// ignored, each with its tag, over the whole copy (`:/`) whatever folder `dir` is. The last two compare against the
/// index, not HEAD, since the move starts from the index. git's failure is `reply_error`'s.
pub(crate) fn git_move_refusal_paths(
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
    named: &str,
) -> Result<Vec<String>, VcsError> {
    let read = |command: &[&str]| {
        let args = [GIT_READ_CONFIG.as_slice(), command].concat();
        reply_bytes(git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited))
    };
    let changed = read(&["diff", "--name-only", "-z", "--no-renames", "--end-of-options", &from.0, &to.0, "--"])?;
    let staged = read(&["diff-index", "--cached", "--name-only", "-z", "--end-of-options", &from.0, "--"])?;
    let worktree =
        read(&["ls-files", "-z", "-t", "-m", "-d", "-o", "--exclude-standard", "--full-name", "--", ":/"])?;
    Ok(paths_in_the_way(&changed, &staged, &worktree, named))
}
