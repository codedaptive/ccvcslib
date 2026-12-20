//! `git_tracked_diff`: the exact bytes of a repository's tracked diff against its checked-out revision, with the
//! caller's per-run variables and `-c` pins.
//!
//! No sibling unit tests: it runs git, which a unit test may not, and has no parse of its own; it is proved by the
//! integration tests in `tests/vcs/git_vcs_runner_reads.rs` and `tests/vcs/git_vcs_uncommitted_diff_as_stored.rs`.

use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_run_api::GitReply;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_run_api::reply_error;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use std::path::Path;

/// The tracked diff's flags, the base it diffs against left off: its quoting, colour, external drivers, text
/// conversion, rename detection, path prefixes and hunk shape (algorithm, context, indent heuristic, blank context
/// lines) pinned, so neither the repository's nor the user's git configuration changes them. The caller adds its own
/// `-c` pins before these. `--binary` writes binary changes as applicable patches, with full object names on those
/// files only (a text file's `index` line keeps abbreviated ones). They are the flags Tensile's runners pin on the
/// diff of a repository's changes.
const DIFF: [&str; 16] = [
    "-c",
    "core.quotepath=off",
    "-c",
    "diff.suppressBlankEmpty=false",
    "diff",
    "--binary",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--no-renames",
    "--diff-algorithm=myers",
    "--unified=3",
    "--inter-hunk-context=0",
    "--no-indent-heuristic",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

/// `git diff` with `pins` and the `DIFF` flags in `dir` against its base, stdout exactly as git wrote it (empty when
/// clean). The base is the checked-out revision (`rev-parse -q --verify HEAD^{commit}`); when that exits 1 (`-q`
/// prints nothing: HEAD is unborn) it is the empty tree, asked of git (`hash-object -t tree --stdin` given no input,
/// so it is right for SHA-1 and SHA-256 repositories alike and needs no `/dev/null`). Any other rev-parse failure is
/// Failed with git's words (masked by `VcsFailure::new`) and its exit status, args and signal carried, "not a git
/// repository" included: a folder that is no repository must not pass for one with no commit and be diffed against
/// the empty tree. At most three git calls,
/// each bounded, each with `GIT_READ_CONFIG` before its subcommand (the diff's before `pins` and `DIFF`, so it writes
/// no refreshed index) and each with `env` as its per-run variables.
pub(crate) fn git_tracked_diff(
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
    pins: &[&str],
) -> Result<Vec<u8>, VcsError> {
    let rev_parse = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "-q", "--verify", "HEAD^{commit}"]].concat();
    let base = match git_run_with_input(dir, &rev_parse, policy, env, None, GitLimit::Bounded) {
        GitReply::Ok(stdout) => String::from_utf8_lossy(&stdout).trim().to_string(),
        GitReply::Exit { status: Some(1), .. } => {
            let tree = [GIT_READ_CONFIG.as_slice(), &["hash-object", "-t", "tree", "--stdin"]].concat();
            reply_text(git_run_with_input(dir, &tree, policy, env, Some(&[]), GitLimit::Bounded))?.trim().to_string()
        }
        GitReply::Exit { status, stderr, args, signal } => {
            return Err(VcsError::Failed({
                let mut value = VcsFailure::new(stderr.trim(), status);
                value.args = args;
                value.signal = signal;
                value
            }))
        }
        other @ (GitReply::Failed(_) | GitReply::NotAWorkingCopy | GitReply::Unavailable) => {
            return Err(reply_error(other))
        }
    };
    let args = [GIT_READ_CONFIG.as_slice(), pins, &DIFF, &[base.as_str()]].concat();
    reply_bytes(git_run_with_input(dir, &args, policy, env, None, GitLimit::Bounded))
}
