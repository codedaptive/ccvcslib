//! `git_tracks_path`: whether a working copy's index tracks a path or any path under it (question 80).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its path check (`check_usable_path`) has its own; it
//! is proved by tests/vcs/git_vcs_tracks_path.rs.

use super::check_usable_path::check_usable_path;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// True when `dir`'s index holds `path` itself or any path under it as a folder, whole parts only, entries left out
/// of the working tree included: `git ls-files -z --cached -- <path>` prints anything. A path `check_usable_path`
/// refuses (empty, a NUL, a leading or trailing `/`, an empty, `.` or `..` part) is Failed("not a usable path: ...")
/// before git runs; a leading `-` is taken as it is, since it follows `--`. Bounded, with `GIT_READ_CONFIG` before
/// the subcommand, `GIT_LITERAL_PATHSPECS=1` (git reads `path` as a literal name, so `a` never matches `ab` or `a*`),
/// `GIT_ENV_STORED` and `GIT_READ_ENV`. A failing reply is its `reply_error`; outside a repository NotAWorkingCopy.
pub(crate) fn git_tracks_path(policy: GitEnvPolicy, dir: &Path, path: &str) -> Result<bool, VcsError> {
    check_usable_path(path, path)?;
    let args = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-z", "--cached", "--", path]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))], &GIT_READ_ENV].concat();
    let reply = git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded);
    Ok(!reply_bytes(reply)?.is_empty())
}
