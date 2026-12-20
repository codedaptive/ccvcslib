//! `git_ignore_rule_files`: the working copy's `info/exclude` and the ignore-rule files configured outside it.

use ccvcslib_git_run::git_run;
use ccvcslib_text::info_exclude_file;
use ccvcslib_git_run::read_dot_git_entry;
use ccvcslib_text::rule_files_in_order;
use super::rule_files_reply::rule_files_reply;
use ccvcslib_text::user_home;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::env::var_os;
use std::path::{Path, PathBuf};

/// `<git dir>/info/exclude` when `dir` has its own `.git` (read from the filesystem, a linked worktree's pointer
/// followed to its per-worktree folder; returned whether or not the file exists), then
/// `git config --get core.excludesFile` in `dir`, read by `rule_files_reply` with `user_home` (`HOME`, or on Windows
/// `USERPROFILE` when `HOME` is unset) for a leading `~`. A failed
/// config call is an Err only when there is no exclude file to return. Same files, in the same order, with `~` taken
/// from `HOME`, as the fork's `readGitExcludeExtraPatterns` and `expandUserPath` (4fdda779
/// src/extraction/index.ts:567-594, :554-558); the Windows `USERPROFILE` fallback is this crate's own, not the fork's.
/// The fork's `-C <rootDir>` names the folder git already runs in, so it is left out here.
pub fn git_ignore_rule_files(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let exclude = info_exclude_file(dir, read_dot_git_entry(dir));
    let reply = git_run(dir, &["config", "--get", "core.excludesFile"], policy);
    rule_files_in_order(exclude, rule_files_reply(reply, user_home(var_os("HOME"), var_os("USERPROFILE")).as_deref()))
}
