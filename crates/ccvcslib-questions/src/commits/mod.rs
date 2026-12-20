mod git_common_ancestor;
mod git_revision_distance;
mod git_commit_index;
mod git_commit_with_hooks;
mod git_commit_details;
mod git_commits_between;
mod git_first_parent_line;
mod git_is_ancestor;
mod git_merge_base;
mod git_change_identity;
mod git_series_comparison;
mod git_hooks_folder;
mod git_message_trailers;
mod git_commit_tree;
mod commit_tree_id;
mod commit_tree_as_configured;
mod git_commit_tree_signed_if_configured;
mod git_commit_with_hooks_signed_if_configured;
mod git_message_with_trailers;
mod git_commit_signature;
mod git_commit_gpgsign;
#[cfg(test)]
mod git_commit_index_tests;
#[cfg(test)]
mod git_commit_with_hooks_tests;
#[cfg(test)]
mod git_commit_tree_tests;
#[cfg(test)]
mod commit_tree_id_tests;
#[cfg(test)]
mod git_commit_tree_signed_if_configured_tests;
#[cfg(test)]
mod git_commit_with_hooks_signed_if_configured_tests;
#[cfg(test)]
mod git_message_with_trailers_tests;
pub use git_change_identity::git_change_identity;
pub use git_commit_details::git_commit_details;
pub use git_commit_index::git_commit_index;
pub use git_commit_signature::git_commit_signature;
pub use git_commit_tree::git_commit_tree;
pub use git_commit_tree_signed_if_configured::git_commit_tree_signed_if_configured;
pub use git_commit_with_hooks::git_commit_with_hooks;
pub use git_commit_with_hooks_signed_if_configured::git_commit_with_hooks_signed_if_configured;
pub use git_commits_between::git_commits_between;
pub use git_common_ancestor::git_common_ancestor;
pub use git_first_parent_line::git_first_parent_line;
pub use git_hooks_folder::git_hooks_folder;
pub use git_is_ancestor::git_is_ancestor;
pub use git_merge_base::git_merge_base;
pub use git_message_trailers::git_message_trailers;
pub use git_message_with_trailers::git_message_with_trailers;
pub use git_revision_distance::git_revision_distance;
pub use git_series_comparison::git_series_comparison;
pub(crate) use commit_tree_as_configured::commit_tree_as_configured;
pub(crate) use commit_tree_id::commit_tree_id;
pub(crate) use git_commit_gpgsign::git_commit_gpgsign;

mod commit_with_hooks_run;
mod commit_hook_refusal;
mod read_hooked_message;
#[cfg(test)]
mod commit_hook_refusal_tests;
#[cfg(test)]
mod read_hooked_message_tests;
#[cfg(test)]
mod git_hooks_folder_tests;
pub(crate) use commit_hook_refusal::commit_hook_refusal;
pub(crate) use commit_with_hooks_run::commit_with_hooks_run;
pub(crate) use read_hooked_message::read_hooked_message;

use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitLimit, GitRequest};
use std::path::Path;

fn hook_request(
    policy: GitEnvPolicy,
    dir: &Path,
    args: &[&str],
    env: &[(&str, Option<&str>)],
    limit: GitLimit,
) -> GitRequest {
    GitRequest {
        cwd: dir.to_path_buf(),
        args: args.iter().map(Into::into).collect(),
        policy,
        env: env.iter().map(|&(key, value)| (key.to_owned(), value.map(str::to_owned))).collect(),
        stdin: None,
        limit,
        control: None,
    }
}
