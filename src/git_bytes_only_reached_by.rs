//! `git_bytes_only_reached_by`: the disk bytes of the objects only the given refs reach.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::reply_line::reply_line;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// What a ref may not hold, refused before git runs (whitespace too): `--exclude` reads its value as a glob
/// (`* ? [ \`), git cannot be given a NUL, and the rest would make git read a revision expression, not a ref name.
const REFUSED: [&str; 10] = ["..", "@{", "^", "~", ":", "?", "*", "[", "\\", "\0"];

/// One `git rev-list --objects --disk-usage --not --exclude=<ref>... --all --not --end-of-options <ref>... --` in
/// `dir`: the on-disk bytes (packed size, or a loose object's file size) of the objects git's walk finds from the refs
/// and not from any other ref, HEADs included. An upper bound: the walk stops at other refs' tips and the parents they
/// share, so an object the refs share with another ref that none of those holds directly (a blob re-added from an
/// older commit) is still counted. No refs is 0 without running git. Before git runs, each ref must start with
/// `refs/`, else Failed("not a full ref name"), and one holding `REFUSED` or whitespace is Failed naming it. An
/// unknown ref is git's exit 128, whose words (`bad revision '<ref>'`) name it. Bounded, with
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`, so
/// the objects
/// reached are the stored ones.
pub(crate) fn git_bytes_only_reached_by(policy: GitEnvPolicy, dir: &Path, refs: &[String]) -> Result<u64, VcsError> {
    if refs.is_empty() {
        return Ok(0);
    }
    for name in refs {
        if !name.starts_with("refs/") {
            return Err(VcsError::Failed("not a full ref name".into()));
        }
        if REFUSED.iter().any(|bad| name.contains(bad)) || name.chars().any(char::is_whitespace) {
            return Err(VcsError::Failed(format!("not a plain ref name: '{name}'").into()));
        }
    }
    let excludes: Vec<String> = refs.iter().map(|name| format!("--exclude={name}")).collect();
    let mut args = [GIT_READ_CONFIG.as_slice(), &["rev-list", "--objects", "--disk-usage", "--not"]].concat();
    args.extend(excludes.iter().map(String::as_str));
    args.extend(["--all", "--not", "--end-of-options"]);
    args.extend(refs.iter().map(String::as_str));
    args.push("--");
    let line = reply_line(git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded))?;
    if !line.bytes().all(|c| c.is_ascii_digit()) {
        return Err(VcsError::Failed(format!("not a byte count: {line:?}").into()));
    }
    line.parse().map_err(|_| VcsError::Failed(format!("byte count out of range: {line}").into()))
}
