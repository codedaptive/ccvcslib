mod git_vcs;
mod git_vcs_default;
mod git_vcs_hooks_dir;
mod git_vcs_release_tags;
mod git_vcs_vcs;
mod git_vcs_under;
mod git_vcs_under_fn;
mod git_vcs_under_run;
mod git_vcs_under_vcs;
mod git_vcs_under_release_tags;
mod git_vcs_under_hooks_dir;
#[cfg(test)]
mod git_vcs_default_tests;

pub use git_vcs::GitVcs;
pub use git_vcs_under::GitVcsUnder;
