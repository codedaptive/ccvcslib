//! `git_ignore_rule_files_by_role`: a working copy's ignore-rule files in reading order, each with its role
//! (question 81).
//!
//! No sibling unit tests: it runs git and reads the filesystem, which a unit test may not; its reads
//! (`info_exclude_file`, `common_dir`, `rule_files_reply`, `user_home`) have their own; it is proved by
//! tests/vcs/git_vcs_ignore_rule_files_by_role.rs.

use super::common_dir::common_dir;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::info_exclude_file::info_exclude_file;
use super::read_dot_git_entry::read_dot_git_entry;
use super::rule_files_reply::rule_files_reply;
use super::user_home::user_home;
use super::{GitEnvPolicy, IgnoreRole, IgnoreRuleFile, VcsError};
use std::env::var_os;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// The exclude entries of `dir`'s own `.git` (`exclude_entries`), then one `ExcludesFile` entry for each path
/// `git config --get core.excludesFile` in `dir` gives, read by `rule_files_reply` with `user_home` exactly as
/// question 5 reads it. Paths are given whether or not the files exist. A failed config read is an Err only when
/// there is no exclude entry; else the exclude entries alone. Bounded, with `GIT_READ_CONFIG` before the subcommand,
/// `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub(crate) fn git_ignore_rule_files_by_role(
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<IgnoreRuleFile>, VcsError> {
    let excludes = exclude_entries(dir);
    let args = [GIT_READ_CONFIG.as_slice(), &["config", "--get", "core.excludesFile"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let reply = git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded);
    match rule_files_reply(reply, user_home(var_os("HOME"), var_os("USERPROFILE")).as_deref()) {
        Ok(configured) => {
            let configured = configured.into_iter().map(|path| IgnoreRuleFile { path, role: IgnoreRole::ExcludesFile });
            Ok(excludes.into_iter().chain(configured).collect())
        }
        Err(error) if excludes.is_empty() => Err(error),
        Err(_) => Ok(excludes),
    }
}

/// Empty when `dir` has no `.git` of its own (or its pointer names no target). With no `<git dir>/commondir`, the git
/// dir is the common dir: one `RepositoryExclude`, question 5's path. With one, question 5's path is the
/// `WorkingCopyExclude`, then `<common dir>/info/exclude` the `RepositoryExclude` when the file reads and names a
/// common dir; unreadable or empty, no `RepositoryExclude`.
fn exclude_entries(dir: &Path) -> Vec<IgnoreRuleFile> {
    let Some(own) = info_exclude_file(dir, read_dot_git_entry(dir)) else {
        return vec![];
    };
    // `info_exclude_file` gives `<git dir>/info/exclude`, so its second ancestor is the git dir it resolved.
    let git_dir = own.ancestors().nth(2).unwrap_or(dir).to_path_buf();
    match fs::read(git_dir.join("commondir")) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            vec![IgnoreRuleFile { path: own, role: IgnoreRole::RepositoryExclude }]
        }
        read => {
            let common = read.ok().and_then(|bytes| common_dir(&git_dir, &bytes));
            let repository = common.map(|common| IgnoreRuleFile {
                path: common.join("info").join("exclude"),
                role: IgnoreRole::RepositoryExclude,
            });
            std::iter::once(IgnoreRuleFile { path: own, role: IgnoreRole::WorkingCopyExclude }).chain(repository).collect()
        }
    }
}
