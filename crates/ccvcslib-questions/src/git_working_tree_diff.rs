//! `git_working_tree_diff`: the exact bytes of the plain diff of the working tree against a commit.
//!
//! Its refusal of a base that is no object id has sibling unit tests; the diff itself runs git, which a unit test may
//! not, and is proved by the integration test in `tests/vcs/git_vcs_build_reads.rs`.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::is_revision_id;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// The exact stdout of `git diff --no-ext-diff --binary <base>` in `dir` (empty when nothing differs): staged and
/// unstaged tracked changes, untracked files left out. `base` must be an object id (`is_revision_id`), checked before
/// git runs. `--no-ext-diff` keeps a configured external diff tool from changing the bytes; `--binary` makes binary
/// changes count, as patches, not as "Binary files differ". The trailing `--` only keeps an id that is also a file
/// name from being ambiguous; it does not change stdout. The repository's and the user's diff configuration still
/// applies, as it does to the plain command. Not `git_uncommitted_diff`: that pins more flags and picks its own base,
/// so its bytes differ; this is the plain diff a build id hashes. One git call with no time limit: a diff stopped
/// under load would leave the build id that hashes it unknown. Run with `GIT_READ_CONFIG` before `diff`, so the diff
/// writes no refreshed index; that setting changes no stdout. Run with `GIT_ENV_STORED` and `GIT_READ_ENV` too.
pub fn git_working_tree_diff(policy: GitEnvPolicy, dir: &Path, base: &Revision) -> Result<Vec<u8>, VcsError> {
    if !is_revision_id(&base.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["diff", "--no-ext-diff", "--binary", &base.0, "--"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    reply_bytes(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Unlimited))
}
