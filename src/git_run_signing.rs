//! `git_run_signing`: the signing run of questions 90 and 91 (section 27, steps 5 and 6): one git that may run a
//! signer, started so it never waits on a person at a terminal, and stopped with its whole group at its limit.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are in
//! `tests/vcs/git_vcs_signed_commits.rs`, and its bound on a pipe held after git exits is
//! `git_run_signing_integration`'s in `src/git_run_signing_tests.rs`.

use super::git_env_sets::git_env_sets;
use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_reply_from::git_reply_from;
use super::git_run_child::git_run_child;
use super::git_spawn_sets::git_spawn_sets;
use super::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;
use std::process::Stdio;

/// What the signing run sets or removes after the run's own `env`, so no caller's pair can undo them (section 27,
/// step 5):
/// - `GPG_TTY` removed: gpg is given no terminal to prompt on;
/// - `SSH_ASKPASS_REQUIRE=never`: ssh starts no askpass program to ask for a passphrase;
/// - `GIT_TERMINAL_PROMPT=0`: git never waits on a terminal prompt.
///
/// A key that needs a passphrase typed then fails at once; one an agent holds still signs.
const SIGNING_ENV: [(&str, Option<&str>); 3] =
    [("GPG_TTY", None), ("SSH_ASKPASS_REQUIRE", Some("never")), ("GIT_TERMINAL_PROMPT", Some("0"))];

/// Runs `git <args>` in `cwd` under `policy` with `git_env_sets`' pairs, then `env`, then `SIGNING_ENV`, `input` as its
/// stdin, through `git_spawn_sets` as the signing run (`GitGroup::session`): whatever the call, on macOS and Linux in a
/// new session with no controlling terminal, on Windows with no console window and in a job object of its own. Its
/// wait is `GitLimit::BoundedWrite` (section 27 step 6, rule 7): never taken as stuck, since a signer waiting on an
/// agent, a pinentry or a key's touch shows no activity, and at the total limit the whole group, signer included, is
/// stopped (`stop_git`) and the answer is Unavailable. A signer still holding a pipe after git exits is bounded by the
/// same limit, counted from when git's wait started: `git_run_child` then gives up its joins and `git_run_joined` stops
/// the whole group (`git_stop`), with the same answer. An unarmed call frees its slot when git is waited for (section
/// 6, item 1) and keeps the group, so the stop at the limit reaches the signer. Read as a `GitReply`
/// (`git_reply_from`).
pub(crate) fn git_run_signing<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: &[u8],
) -> GitReply {
    let env = [env, &SIGNING_ENV[..]].concat();
    git_reply_from(
        git_spawn_sets(cwd, args, policy, &git_env_sets(policy), &env, Stdio::piped(), true)
            .and_then(|(child, slot)| git_run_child(child, slot, cwd, args, Some(input), GitLimit::BoundedWrite)),
        args,
    )
}
