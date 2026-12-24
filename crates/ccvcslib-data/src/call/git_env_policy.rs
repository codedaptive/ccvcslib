//! Which inherited git variables a git call of the server removes (`GitEnvPolicy`); the rule itself is
//! `git_env_removes`, and what a call then sets is `git_env_sets` (a hook run's own is in `git_hook_run`).

/// What a git call removes from the environment it inherits, so git answers about the directory it is run in
/// and not about a repository, ceiling or config an inherited variable names. Both policies then set the same
/// three variables (`git_env_sets`; a hook run sets its own two): `LC_ALL=C`, `GIT_TERMINAL_PROMPT=0` and
/// `GIT_OPTIONAL_LOCKS=0`, so git's stderr reads in English, it never waits on a credentials prompt, and git skips the
/// locks it takes only to refresh the index. Every git also gets its slot's token, `CCVCSLIB_GIT_SLOT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitEnvPolicy {
    Lifecycle,
    Hook,
}
