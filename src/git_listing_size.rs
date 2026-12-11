//! `git_listing_size`: how many characters a listing git prints for a person holds.

use super::check_full_revision_id::check_full_revision_id;
use super::exit_signal::exit_signal;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_counted::git_run_counted;
use super::is_option_like::is_option_like;
use super::masked_args::masked_args;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, Listing, Revision, VcsError};
use std::path::Path;

/// Before every listing: no pager, colour off whatever `color.ui` the user's configuration sets, and
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`), which keeps the diff runs from writing a refreshed index (the
/// status listing is covered by `GIT_OPTIONAL_LOCKS=0`).
const PLAIN: [&str; 5] = ["--no-pager", "-c", "color.ui=never", GIT_READ_CONFIG[0], GIT_READ_CONFIG[1]];

/// The status run's command. `color.status` outranks `color.ui` and status has no `--no-color`, so it is set too.
const STATUS: [&str; 4] = ["-c", "color.status=never", "status", "--long"];

/// The characters `listing` prints in `dir`, counted by `git_run_counted` as git writes them:
/// - LogWithPatches: `log -p --no-color --no-ext-diff --end-of-options <base>..<tip> -- <paths>`;
/// - Diff: `diff --no-color --no-ext-diff --end-of-options <from> <to> -- <paths>`;
/// - DiffToWorkingCopy: `diff --no-color --no-ext-diff HEAD -- <paths>`;
/// - Status: `-c color.status=never status --long`;
///
/// each after `PLAIN`, with `GIT_LITERAL_PATHSPECS=1`; no paths is git's whole listing. The rest of the user's
/// configuration applies, and replace refs and grafts are read as plain git reads them, since the count stands for what
/// plain git prints. Every revision must be a full id (`is_full_revision_id`), else Failed("not a revision id"), and a
/// path starting with `-` or holding a NUL is Failed("not a usable path"), both before git runs. Exit 0 is the count;
/// any other exit is `reply_error`'s reading of git's exit code, stderr, args and signal (NotAWorkingCopy outside a
/// repository, else Failed); `git_run_counted`'s error is the answer (NotAWorkingCopy when `dir` does not exist or is
/// not a folder, Unavailable, or Failed when git cannot be started, its output could not be read or its wait failed).
/// Bounded, with
/// `GIT_READ_ENV`. The index stays
/// byte-identical: `GIT_OPTIONAL_LOCKS=0` (`git_env_sets`) and `diff.autoRefreshIndex=false` (`GIT_READ_CONFIG`, in
/// `PLAIN`) together keep diff and status from writing a refreshed one; optional locks off alone still lets a diff
/// against the working copy rewrite it.
pub(crate) fn git_listing_size(policy: GitEnvPolicy, dir: &Path, listing: Listing) -> Result<u64, VcsError> {
    let args = listing_args(&listing)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let env = [[("GIT_LITERAL_PATHSPECS", Some("1"))].as_slice(), &GIT_READ_ENV].concat();
    let (status, count, stderr) = git_run_counted(dir, &args, policy, &env, GitLimit::Bounded)?;
    if status.success() {
        return Ok(count);
    }
    let (stderr, signal) = (String::from_utf8_lossy(&stderr).into_owned(), exit_signal(&status));
    Err(reply_error(GitReply::Exit { status: status.code(), stderr, args: masked_args(&args), signal }))
}

/// The arguments of `listing`'s run, after the refusals that come before git runs.
fn listing_args(listing: &Listing) -> Result<Vec<String>, VcsError> {
    let (command, checked, operands, paths): (&[&str], Vec<&Revision>, Vec<String>, &[String]) = match listing {
        Listing::LogWithPatches { base, tip, paths } => (
            &["log", "-p", "--no-color", "--no-ext-diff", "--end-of-options"],
            vec![base, tip],
            vec![format!("{}..{}", base.0, tip.0)],
            paths,
        ),
        Listing::Diff { from, to, paths } => (
            &["diff", "--no-color", "--no-ext-diff", "--end-of-options"],
            vec![from, to],
            vec![from.0.clone(), to.0.clone()],
            paths,
        ),
        Listing::DiffToWorkingCopy { paths } => {
            (&["diff", "--no-color", "--no-ext-diff", "HEAD"], vec![], vec![], paths)
        }
        Listing::Status => return Ok(PLAIN.iter().chain(&STATUS).map(ToString::to_string).collect()),
    };
    for revision in checked {
        check_full_revision_id(revision)?;
    }
    if paths.iter().any(|path| is_option_like(path) || path.contains('\0')) {
        return Err(VcsError::Failed("not a usable path".into()));
    }
    let head = PLAIN.iter().chain(command).map(ToString::to_string);
    Ok(head.chain(operands).chain(["--".to_string()]).chain(paths.iter().cloned()).collect())
}
