//! `git_hooks_folder`: the folder git runs a repository's hooks from, and the `core.hooksPath` that chose it.
//!
//! No sibling unit tests: it only runs git and reads its replies, refusing nothing before a run; its ZITs are
//! `hooks_folder` in `tests/vcs/git_vcs_tree_and_misc_reads.rs` and `GitVcs::hooks_dir`'s in
//! `tests/vcs/git_vcs_worktrees.rs`.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_run_api::GitReply;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_run_api::reply_error;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, HooksFolder, VcsError};
use std::path::{Path, PathBuf};

/// Two bounded runs in `dir`, each with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand and
/// `GIT_ENV_STORED` and `GIT_READ_ENV` as its environment. The folder is `git rev-parse --path-format=absolute
/// --git-path hooks` read by `reply_utf8_line` (one trailing line feed stripped; empty or not UTF-8 is Failed; outside
/// a repository NotAWorkingCopy): git resolves `core.hooksPath` itself, a relative value against the working copy's
/// top, or in a bare repository against its store, and otherwise answers the shared store's `hooks`, so a linked
/// worktree gets the shared folder. `configured` is `git config --get core.hooksPath`, read by `configured_reply`.
pub fn git_hooks_folder(policy: GitEnvPolicy, dir: &Path) -> Result<HooksFolder, VcsError> {
    let run = |command: &[&str]| {
        let args = [GIT_READ_CONFIG.as_slice(), command].concat();
        git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded)
    };
    let folder = reply_utf8_line(run(&["rev-parse", "--path-format=absolute", "--git-path", "hooks"]))?;
    let configured = configured_reply(run(&["config", "--get", "core.hooksPath"]))?;
    Ok(HooksFolder { folder: PathBuf::from(folder), configured })
}

/// `git config --get`'s reply: exit 0 is the value as written, one trailing line feed stripped and nothing else (an
/// empty value stays Some("")), Failed("answer is not UTF-8") when it is not UTF-8; exit 1, git's "not set", is None;
/// any other reply is the error `reply_error` reads from it, git's exit code carried.
fn configured_reply(reply: GitReply) -> Result<Option<String>, VcsError> {
    match reply {
        GitReply::Ok(mut bytes) => {
            if bytes.last() == Some(&b'\n') {
                bytes.pop();
            }
            String::from_utf8(bytes).map(Some).map_err(|_| VcsError::Failed("answer is not UTF-8".into()))
        }
        GitReply::Exit { status: Some(1), .. } => Ok(None),
        other => Err(reply_error(other)),
    }
}
