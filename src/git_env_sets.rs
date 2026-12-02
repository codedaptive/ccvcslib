//! `git_env_sets`: the variables every git call of the crate but a hook run (`git_hook_run`) sets, after the inherited ones
//! are removed.

use super::GitEnvPolicy;

/// The `(name, value)` pairs a git call under `policy` sets, the same four for both policies:
/// - `LC_ALL=C`: git's stderr reads in English, so the replies that read its words read the same in every locale;
/// - `GIT_TERMINAL_PROMPT=0`: git never waits on a terminal prompt for credentials, which would hold the call (a
///   bounded one until its bound, an unlimited one for good);
/// - `GIT_OPTIONAL_LOCKS=0`: git skips the locks it takes only to refresh the index (a status's), so such a read does
///   not contend with the user's own git; a diff against the working copy still refreshes the index unless the
///   read passes `GIT_READ_CONFIG`, which sets `diff.autoRefreshIndex=false`;
/// - `CCVCSLIB_IN_GIT=1`: a process that finds it in its own environment starts its git without a slot
///   (`take_git_slot`), and hooks inherit it, so a hook's own questions never wait on the slot their parent git holds.
///   Its name does not start with `GIT_`, so Hook's removal of the inherited `GIT_*` names keeps it.
///
/// Hook sets them too: the worktree hook's `rev-parse` must neither prompt nor lock, its locale matters as much, and
/// its own git's hooks must not wait on a slot either.
pub(crate) fn git_env_sets(policy: GitEnvPolicy) -> [(&'static str, &'static str); 4] {
    match policy {
        GitEnvPolicy::Lifecycle | GitEnvPolicy::Hook => [
            ("LC_ALL", "C"),
            ("GIT_TERMINAL_PROMPT", "0"),
            ("GIT_OPTIONAL_LOCKS", "0"),
            ("CCVCSLIB_IN_GIT", "1"),
        ],
    }
}
