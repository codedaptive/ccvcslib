use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, GIT_READ_ENV};
use std::path::Path;

mod folder_entries;
use folder_entries::folder_entries;
mod holds_git;
use holds_git::holds_git;
mod read_ignore_level;
use read_ignore_level::read_ignore_level;
mod walk_ignored_root;
use walk_ignored_root::walk_ignored_root;
mod git_ignore_rule_files;
mod git_ignored_folders;
mod git_is_ignored;
mod git_untracked_folders;
mod rule_files_reply;
mod git_ignore_rule_files_by_role;
mod git_folder_ignored_files;
mod git_folder_ignored_folders;
#[cfg(test)]
mod rule_files_reply_tests;
pub use git_folder_ignored_files::git_folder_ignored_files;
pub use git_folder_ignored_folders::git_folder_ignored_folders;
pub use git_ignore_rule_files::git_ignore_rule_files;
pub use git_ignore_rule_files_by_role::git_ignore_rule_files_by_role;
pub use git_ignored_folders::git_ignored_folders;
pub use git_is_ignored::git_is_ignored;
pub use git_untracked_folders::git_untracked_folders;
pub(crate) use rule_files_reply::rule_files_reply;

fn read_request(policy: GitEnvPolicy, dir: &Path, args: &[&str]) -> GitRequest {
    GitRequest {
        cwd: dir.into(),
        args: GIT_READ_CONFIG.iter().chain(args).map(Into::into).collect(),
        policy,
        env: GIT_ENV_STORED.into_iter().chain(GIT_READ_ENV)
            .map(|(key, value)| (key.into(), value.map(String::from))).collect(),
        stdin: None,
        limit: GitLimit::Bounded,
        control: None,
    }
}
#[cfg(test)]
mod folder_entries_tests;
#[cfg(test)]
mod git_folder_ignored_files_tests;
#[cfg(test)]
mod git_folder_ignored_folders_tests;
#[cfg(test)]
mod git_ignore_rule_files_tests;
#[cfg(test)]
mod git_ignore_rule_files_by_role_tests;
#[cfg(test)]
mod git_ignored_folders_tests;
#[cfg(test)]
mod git_is_ignored_tests;
#[cfg(test)]
mod git_untracked_folders_tests;
#[cfg(test)]
mod holds_git_tests;
#[cfg(test)]
mod read_ignore_level_tests;
#[cfg(test)]
mod walk_ignored_root_tests;

#[cfg(test)]
fn assert_read(run: &ccvcslib_run_api::ScriptedGitRun, dir: &Path, args: &[&str]) {
    use ccvcslib_run_api::GitAsked;
    let calls = run.asked();
    let [GitAsked::Reply(request)] = calls.as_slice() else { panic!("{calls:?}") };
    assert_eq!(request.cwd, dir);
    assert_eq!(request.args[..2], ["-c", "diff.autoRefreshIndex=false"]);
    assert_eq!(&request.args[2..], args);
    assert_eq!(request.policy, GitEnvPolicy::Hook);
    assert_eq!(request.env, [
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
        ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
    ]);
    assert_eq!(request.limit, GitLimit::Bounded);
    assert!(request.stdin.is_none() && request.control.is_none());
}
