//! `GIT_READ_CONFIG`: the config a read gives git so that its diff runs write no refreshed index (a status read is
//! kept from it by `GIT_OPTIONAL_LOCKS=0`).
//!
//! No sibling unit tests: it is a constant, and what it does is git's; its ZITs are the index-unchanged tests in
//! `tests/vcs`.

/// `-c diff.autoRefreshIndex=false`, which a read passes before its subcommand so that a diff against the working
/// copy refreshes no index.
/// `GIT_OPTIONAL_LOCKS=0` (`git_env_sets`) alone does not keep the index untouched: git rewrites it with refreshed
/// stat data for a diff against the working copy even with optional locks off (measured on git 2.56), unless
/// `diff.autoRefreshIndex` is false. Given by `-c`, git applies it after every config file, so no user's or
/// repository's setting turns the refresh back on.
pub(crate) const GIT_READ_CONFIG: [&str; 2] = ["-c", "diff.autoRefreshIndex=false"];
