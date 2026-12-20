//! `git_env_sets`: the variables every git call of the crate but a hook run (`git_hook_run`) sets, after the inherited ones
//! are removed.

use ccvcslib_data::GitEnvPolicy;

/// The `(name, value)` pairs a git call under `policy` sets, the same three for both policies:
/// - `LC_ALL=C`: git's stderr reads in English, so the replies that read its words read the same in every locale;
/// - `GIT_TERMINAL_PROMPT=0`: git never waits on a terminal prompt for credentials, which would hold the call (a
///   bounded one until its bound, an unlimited one for good);
/// - `GIT_OPTIONAL_LOCKS=0`: git skips the locks it takes only to refresh the index (a status's), so such a read does
///   not contend with the user's own git; a diff against the working copy still refreshes the index unless the
///   read passes `GIT_READ_CONFIG`, which sets `diff.autoRefreshIndex=false`.
///
/// Hook sets them too: the worktree hook's `rev-parse` must neither prompt nor lock, and its locale matters as much.
/// The slot's token (`GIT_SLOT_VAR`) is not among them: `git_spawn_sets` sets it after every pair, from the slot taken.
pub fn git_env_sets(policy: GitEnvPolicy) -> [(&'static str, &'static str); 3] {
    match policy {
        GitEnvPolicy::Lifecycle | GitEnvPolicy::Hook => {
            [("LC_ALL", "C"), ("GIT_TERMINAL_PROMPT", "0"), ("GIT_OPTIONAL_LOCKS", "0")]
        }
    }
}
