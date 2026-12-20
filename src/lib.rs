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
#[path = "git_mid_rewrite_tests.rs"]
mod git_mid_rewrite_integration;
#[cfg(test)]
#[path = "git_own_repository_tests.rs"]
mod git_own_repository_integration;
#[cfg(test)]
mod vcs_tests;
#[cfg(test)]
mod vcs_hooks_tests;
#[cfg(test)]
mod vcs_reads_tests;
#[cfg(test)]
mod vcs_remotes_tests;
#[cfg(test)]
mod vcs_working_copies_tests;
#[cfg(test)]
mod vcs_writes_tests;
#[cfg(test)]
mod git_commit_details_tests;
#[cfg(test)]
mod git_commits_between_tests;
#[cfg(test)]
mod git_first_parent_line_tests;
#[cfg(test)]
mod git_is_ancestor_tests;
#[cfg(test)]
mod git_merge_base_tests;
#[cfg(test)]
mod git_change_identity_tests;
#[cfg(test)]
mod git_series_comparison_tests;
#[cfg(test)]
mod git_tree_entry_tests;
#[cfg(test)]
mod git_bytes_only_reached_by_tests;
#[cfg(test)]
mod git_is_valid_ref_name_tests;
#[cfg(test)]
mod git_ref_value_tests;
#[cfg(test)]
mod git_refs_under_tests;
#[cfg(test)]
mod git_remote_push_urls_tests;
#[cfg(test)]
mod git_remote_refs_tests;
#[cfg(test)]
mod git_make_working_copy_at_tests;
#[cfg(test)]
mod git_working_tree_diff_tests;
#[cfg(test)]
mod git_record_nested_repository_tests;
#[cfg(test)]
mod git_track_paths_with_kinds_tests;
#[cfg(test)]
mod git_copy_repository_at_tests;
#[cfg(test)]
mod git_changed_between_tests;
#[cfg(test)]
mod git_revision_distance_tests;
#[cfg(test)]
mod git_vcs_default_tests;
#[cfg(test)]
mod git_vcs_under_run_tests;
#[cfg(test)]
mod git_file_at_revision_tests;
#[cfg(test)]
mod git_file_bytes_at_revision_tests;
#[cfg(test)]
mod git_added_lines_tests;
#[cfg(test)]
mod git_listing_size_tests;
#[cfg(test)]
mod git_files_at_revision_tests;
#[cfg(test)]
mod git_stored_contents_tests;
#[cfg(test)]
#[path = "wait_bounded_tests.rs"]
mod wait_bounded_integration;
#[cfg(all(test, unix))]
#[path = "ref_writes_unlimited_tests.rs"]
mod ref_writes_unlimited_integration;
pub use ccvcslib_data::AddedLines;
pub use ccvcslib_data::CallControl;
pub use ccvcslib_data::CancelHandle;
pub use ccvcslib_data::ChangeKind;
pub use ccvcslib_data::ChangedPath;
pub use ccvcslib_data::Changes;
pub use ccvcslib_data::ChangesSince;
pub use ccvcslib_data::CheckedOut;
pub use ccvcslib_data::CommitDetails;
pub use ccvcslib_data::CommitHook;
pub use ccvcslib_data::CommitSignature;
pub use ccvcslib_data::Exclude;
pub use ccvcslib_data::Expected;
pub use ccvcslib_data::FetchOutcome;
pub use ccvcslib_data::FileKindSettings;
pub use ccvcslib_data::ConfigScope;
pub use ccvcslib_data::ConfigSetting;
pub use ccvcslib_data::GitEnvPolicy;
pub use ccvcslib_text::git_env_removed;
pub use ccvcslib_data::HookedCommit;
pub use ccvcslib_data::SignedCommitOutcome;
pub use ccvcslib_data::SignedHookedCommit;
pub use ccvcslib_data::HooksFolder;
pub use ccvcslib_data::IgnoreRole;
pub use ccvcslib_data::IgnoreRuleFile;
pub use ccvcslib_data::IndexEntry;
pub use ccvcslib_data::IndexTreeOutcome;
pub use ccvcslib_data::LineRange;
pub use ccvcslib_data::Listing;
pub use ccvcslib_data::MergeOutcome;
pub use ccvcslib_data::MoveOutcome;
pub use ccvcslib_data::MoveRefsOutcome;
pub use ccvcslib_data::NestedPin;
pub use ccvcslib_data::OperationLabel;
pub use ccvcslib_data::OwnRepository;
pub use ccvcslib_data::PathContent;
pub use ccvcslib_data::Person;
pub use ccvcslib_data::PushCheck;
pub use ccvcslib_data::PushOutcome;
pub use ccvcslib_data::PushReport;
pub use ccvcslib_data::PushRefusal;
pub use ccvcslib_data::RefMove;
pub use ccvcslib_data::RefPush;
pub use ccvcslib_data::RefValue;
pub use ccvcslib_data::ReplayOutcome;
pub use ccvcslib_data::Revision;
pub use ccvcslib_data::RevisionEntry;
pub use ccvcslib_data::RevisionEntryKind;
pub use ccvcslib_data::SeriesRange;
pub use ccvcslib_data::SiblingWorkingCopy;
pub use ccvcslib_data::SignatureVerdict;
pub use ccvcslib_data::Stop;
pub use ccvcslib_data::SystemVersion;
pub use ccvcslib_data::TrackedEntry;
pub use ccvcslib_data::TreeEntry;
pub use ccvcslib_data::TreeEntryAt;
pub use ccvcslib_data::TreeWithPathsOutcome;
pub use ccvcslib_data::TreeWithPathsRefusal;
pub use ccvcslib_data::UncommittedPath;
pub use ccvcslib_api::Vcs;
pub use ccvcslib_api::VcsHooks;
pub use ccvcslib_api::VcsReads;
pub use ccvcslib_api::VcsRemotes;
pub use ccvcslib_api::VcsWorkingCopies;
pub use ccvcslib_api::VcsWrites;
pub use ccvcslib_data::VcsError;
pub use ccvcslib_data::VcsFailure;
pub use ccvcslib_data::WorkTreeState;
pub use ccvcslib_data::WorkingCopyChanges;
pub use ccvcslib_data::WorkingCopyFiles;
pub use ccvcslib_data::WorktreeLink;
pub use git_vcs::GitVcs;
pub use git_vcs_under::GitVcsUnder;
