use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_text::parse_checked_out;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{CheckedOut, GitEnvPolicy, VcsError};
use std::path::Path;

/// `git status --porcelain=v2 --branch -z --untracked-files=no --no-renames --ignore-submodules=all` in `dir`, read by
/// `parse_checked_out`: the full ref HEAD names (None when detached) and its commit (None when unborn). One run, so the
/// two stood together: `status` prints both for this working copy alone, an unborn branch's name included, while
/// `symbolic-ref` and `rev-parse` each print one. The flags only drop work the headers do not need (untracked files,
/// rename detection, submodule scans). A branch with an upstream also gets its upstream headers, which the parser does
/// not read. Outside a working copy NotAWorkingCopy; any other git error Failed. Bounded, with
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, as every read
/// passes it, `GIT_ENV_STORED` and `GIT_READ_ENV`, so the commit is the stored one. Status leaves the index untouched
/// through `GIT_OPTIONAL_LOCKS=0` (`git_env_sets`), not the config.
pub fn git_checked_out(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<CheckedOut, VcsError> {
    let args = [
        "status",
        "--porcelain=v2",
        "--branch",
        "-z",
        "--untracked-files=no",
        "--no-renames",
        "--ignore-submodules=all",
    ];
    let reply = run.reply(&read_request(dir, &args, policy))?;
    parse_checked_out(&reply_bytes(reply)?)
}
