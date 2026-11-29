//! `GIT_NO_HOOKS`: the `-c` value that turns every git hook off for one call.

/// `core.hooksPath` set to an empty path (`/dev/null`, `NUL` on Windows), passed as `-c` so it outranks the user's
/// global and system config: no hook runs, a global `core.hooksPath` included. `git_make_repository` and
/// `git_stage_all` pass it, and `git_commit_index` with `CommitHooks::Off` (Orc-Temperare #18433: a global
/// post-index-change or reference-transaction hook ran in Tao's case repositories).
pub(crate) const GIT_NO_HOOKS: &str = if cfg!(windows) { "core.hooksPath=NUL" } else { "core.hooksPath=/dev/null" };
