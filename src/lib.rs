//! ccvcslib, the Code Chi VCS library, copied from Tessera's crates/vcs at eb05b2ae2: a leaf crate that answers the
//! questions Code Chi tools ask the version control system. It holds the trait `Vcs` (methods answering its
//! questions, in neutral words), the five capability traits that split it (`VcsReads`, `VcsWrites`,
//! `VcsWorkingCopies`, `VcsRemotes`, `VcsHooks`) and its implementations, `GitVcs` and `GitVcsUnder` (the same
//! `GitVcs` with each call under a `CallControl`), where `GitVcs`'s methods each make at most three git calls
//! (every count here is for a call with no deadline and no handle; with either, `add_paths`, `choose_paths`,
//! `commit_index`, `fetch_ref`, `fill_working_copy`, `make_empty_working_copy`, `move_refs`, `move_working_copy`,
//! `pack_store`, `push_refs`, `push_refs_atomic`, `put_on_branch`, `record_nested_repository`, `set_index`,
//! `stage_all` and `track_paths_with_kinds` make at most one bounded `rev-parse --absolute-git-dir --git-common-dir`
//! more for their lock paths (none when there is no lock path to read), `write_paths_from` up to two (before the
//! fetch and before the restore) and `sparse_off` one (its own; its private-index fill reads none),
//! `commit_index` also `symbolic-ref`, `push_refs` and `push_refs_atomic` also
//! `config`, and `make_repository` on an existing repository the rev-parse alone) but `track_paths_with_kinds`,
//! which makes four (add, the folder's prefix, the listing, the index write: the write
//! reads its paths from the top of the working copy, so it needs the prefix, and the listing takes no pathspec file),
//! `move_refs`, which makes one transaction plus, only when git refuses it, one read per ref up to the first stale
//! one (`put_on_branch` makes two: the branch read, then the HEAD write; `commit_tree` and `message_with_trailers` one
//! each; `commit_tree_signed_if_configured` up to three: the `commit.gpgsign` config read, `commit_tree`'s
//! commit-tree, and only when signing the signing run's commit-tree -S, none on a refusal; `merge_trees` one run;
//! `replay_onto` one run after the `replay -h` probe, which `git_replay_usage` keeps per
//! git program and which is all `can_replay` runs), `files_as_tree`, which makes up to eight (rev-parse, read-tree, the
//! config read, and only on a partial copy ls-files, sparse-checkout check-rules and, when an entry is outside the
//! cone, update-index, then add with the excludes, write-tree), `commit_with_hooks`, up to twelve (rev-parse
//! --is-bare-repository, cat-file, read-tree; in a working copy the config read, and only on a partial copy rev-parse
//! --show-cdup, ls-files, sparse-checkout check-rules and, when an entry outside the cone has no file on disk,
//! update-index; then the pre-commit and commit-msg hook runs, write-tree and commit-tree; none on a refusal before
//! any run), `commit_with_hooks_signed_if_configured`, up to fourteen (`commit_with_hooks`' runs plus the
//! `commit.gpgsign` config read before the first of them, and only when signing the signing run's commit-tree -S
//! after its commit-tree; none on a refusal before any run, and no signing run after a hook's refusal),
//! `index_as_tree`, up to four (rev-parse for the index path, write-tree, and only
//! when write-tree fails rev-parse --show-toplevel and ls-files), `tree_with_paths`, up to five (up to two ls-tree
//! reads, read-tree, update-index, write-tree; none on a refusal), `write_blob` one, `tree_of_entries` up to two
//! (update-index, write-tree; none on a refusal), `set_index`, up to seven (cat-file, read-tree --reset, the config
//! read, then only on a partial copy rev-parse --show-cdup, ls-files, sparse-checkout check-rules and, when an entry
//! outside the cone has no file on disk, update-index; up to eight with a deadline or handle, the lock paths'
//! rev-parse first), `move_working_copy`, five
//! when it moves (two cat-file tree checks, update-index --refresh, the read-tree -n dry-run check, read-tree -m -u),
//! seven when the check refuses and eight when the move refuses (each refusal adds diff, diff-index and ls-files),
//! `write_paths_from`, four to seven (cat-file, ls-tree, the prefetch's ls-tree -r, then cat-file --batch-check when
//! the paths hold blobs, config when any is missing and fetch when there is a promisor remote, then restore; the
//! cat-file alone with no paths, cat-file and ls-tree when a path is missing), `make_empty_working_copy` one,
//! `fill_working_copy` two (read-tree --reset, checkout-index), `choose_paths` up to three (sparse-checkout set,
//! rev-parse --git-path index, and read-tree -m -u only with no index file), `add_paths` one,
//! `remove_working_copy` one, `sparse_off` two to four (rev-parse --git-path index; with no index file
//! a fill through a private index, read-tree --reset and checkout-index, then sparse-checkout disable; with one,
//! the config read, `is_sparse`'s ls-files only when the index file cannot answer, then sparse-checkout disable
//! unless the copy is whole), and `fetch_ref`,
//! `push_refs`, `push_refs_atomic` and `pack_store` one each, bounded but
//! for the build id's two reads, `stored_contents`' read, `remote_refs`' network read, the network writes of
//! `fetch_ref`, `push_refs` and `push_refs_atomic`, `pack_store`'s packing, the ref writes of `move_refs` and
//! `put_on_branch` (their lock-path and ref reads stay bounded), and the copies and writes, which have no time limit
//! (among them `track_paths_with_kinds`' add, listing and index write, every run but the lock-path
//! rev-parses of `set_index`, `move_working_copy`, `write_paths_from`, `make_empty_working_copy`,
//! `fill_working_copy`, `choose_paths` and `add_paths`, `sparse_off`'s fill and disable, `stage_all`'s add -A,
//! `record_nested_repository`'s
//! update-index, `make_repository`'s init, every run of `remove_working_copy`, and the set-up and hook runs of
//! `commit_with_hooks` and `commit_with_hooks_signed_if_configured`); its prefix read, `sparse_off`'s rev-parse
//! --git-path index, config read and ls-files,
//! `commit_tree`'s and `write_blob`'s object writes, every run of `commit_tree_signed_if_configured`,
//! `commit_with_hooks`' write-tree and commit-tree, `commit_with_hooks_signed_if_configured`'s config read,
//! write-tree, commit-tree and signing run, every run of
//! `merge_trees` to `tree_with_paths` and of `tree_of_entries` stay bounded; of these bounded runs, the index
//! writers (`read-tree`, `update-index`, `files_as_tree`'s `add --sparse -A`, `write-tree`) and the signing run
//! (`git_run_signing`) are never taken as stuck, only stopped at the total limit (`GitLimit::BoundedWrite`). The
//! other calls (`listing_size` one, bounded, through the counting run `git_run_counted`; `system_version` one,
//! bounded; `commit_signature` up to two, bounded: cat-file --batch, then log unless the id is not a commit;
//! `is_sparse` none, reading the index file, or one bounded ls-files when the index is not read; `tracks_path` one
//! ls-files, bounded; `ignore_rule_files_by_role` one config, bounded; `file_kind_settings` one config, bounded;
//! `config_origin` one config, bounded, plus a top-level rev-parse when git printed a relative origin;
//! `uncommitted_paths` up to three: status, top level, hash-object;
//! `uncommitted_diff` up to three: rev-parse, hash-object, diff;
//! `uncommitted_diff_as_stored` up to three: rev-parse, hash-object, diff;
//! `own_repository`, `mid_rewrite`, `worktree_link`, `folder_ignored_files`, `folder_ignored_folders`,
//! `sparse_leaves_out` and `head_watch_paths` none, reading the
//! files; `track_paths_with_kinds`, `stored_contents`,
//! `bytes_only_reached_by`, `move_refs`, `push_refs` and `push_refs_atomic` none when given no paths, ids, refs,
//! moves or pushes), with `GitVcs`'s own git-only methods off the trait (`hooks_dir`, `release_tags`). The two
//! runs (`git_run_output`, which `git_run_with_input`, `git_run` and `git_run_unlimited` read, and
//! `git_run_counted`, which counts stdout's characters as they arrive), the spawn both run over (`git_spawn`), the
//! start it, the hook run (`git_hook_run`) and the signing run (`git_run_signing`) share (`git_spawn_sets`), the slot
//! under the cap on git processes taken
//! before each start (`take_git_slot`: a slot file, a nested one, or an in-process place, named to git in
//! `CCVCSLIB_GIT_SLOT`), the command started (`git_command`) and its environment (`git_env_sets`; the hook run's own
//! is `HOOK_RUN_SETS`), the wait all three use (`git_wait`; `git_run_output`, `git_hook_run` and `git_run_signing`
//! reach it through
//! `git_run_child`), its time limit (`GitLimit`,
//! `git_limit_bounds`), its no-progress wait (`wait_bounded`, `read_child_activity`), the unlimited one
//! (`wait_until_stopped`), the guard that arms a call's `CallControl` on its thread (`CallScope`), and the group each
//! git runs in under a control (`GitGroup`, `WindowsJob` on Windows) with the stop sent to it (`git_stop`) are
//! crate-private, so no caller
//! runs a git command of its own choosing or picks its limit. Public are the environment policy (`GitEnvPolicy`,
//! and `git_env_removed`, which applies it to a list of names) and the types the questions take and answer with.
//! Past the charter's 150 lines because it is the bridge of a flat crate: one declaration per file and nothing else.

mod added_lines;
mod change_kind;
mod changed_path;
mod changes;
mod changes_since;
mod checked_out;
mod commit_hook;
mod hooked_commit;
mod signed_commit_outcome;
mod signed_hooked_commit;
mod exit_error_with_stdout;
mod child_activity;
mod child_is_working;
mod counted_read;
mod dot_git_entry;
mod file_at_revision_reply;
mod file_bytes_at_revision_reply;
mod git_added_lines;
mod git_file_bytes_at_revision;
mod parse_added_lines;
mod parse_hunk_header;
mod unquote_c_path;
mod fork_path_order;
mod git_changed_between;
mod git_changes;
mod git_common_ancestor;
mod git_dirty_paths;
mod git_env_policy;
mod git_env_removed;
mod git_env_removes;
mod git_env_sets;
mod git_env_stored;
mod git_read_config;
mod git_read_env;
mod git_file_at_revision;
mod git_files;
mod git_files_at_revision;
mod git_ignore_rule_files;
mod git_ignored_folders;
mod git_is_ignored;
mod git_mid_rewrite;
mod git_nested_repositories;
mod git_own_repository;
mod git_reply;
mod git_reply_from;
mod git_resolve_revision;
mod git_revision;
mod git_revision_distance;
mod git_run;
mod git_run_output;
mod git_run_child;
mod git_run_counted;
mod git_run_joined;
mod git_abandon;
mod git_read_failure;
mod git_joined_read;
mod git_command;
mod git_wait;
mod git_slot;
mod git_slot_count;
mod git_slot_folder;
mod git_slot_folder_usable;
#[cfg(unix)]
mod is_private_slot_folder;
#[cfg(unix)]
mod is_private_slot_file;
mod git_slot_order;
mod git_slot_held;
mod git_slot_in_process;
mod git_slot_token;
mod git_slot_var;
mod git_slot_wait;
mod in_process_place;
mod in_process_place_drop;
mod open_slot_file;
mod read_git_slot_token;
mod slot_try;
mod take_git_slot;
mod take_in_process_place;
mod try_slot_file;
mod try_take_place;
mod git_spawn;
mod git_spawn_sets;
mod start_retry;
mod not_a_folder;
mod git_run_unlimited;
mod git_run_with_input;
mod git_run_signing;
mod git_limit;
mod git_limit_bounds;
#[cfg(test)]
mod shortened_git_bounds;
mod git_shared_store;
mod git_top_level;
mod git_make_working_copy_at;
mod git_tracked_entries;
mod git_copy_repository_at;
mod git_make_repository;
mod git_nested_repository_pins;
mod git_record_nested_repository;
mod git_track_paths_with_kinds;
mod git_program;
mod git_stage_all;
mod git_commit_index;
mod git_hook_run;
mod git_commit_with_hooks;
mod commit_with_hooks_run;
mod hooks_run;
mod git_no_hooks;
mod git_person_vars;
mod git_is_valid_ref_name;
mod git_ref_value;
mod git_refs_under;
mod git_remote_push_urls;
mod git_remote_refs;
mod git_checked_out;
mod git_own_store;
mod git_partial_paths;
mod git_working_copy_changes;
mod parse_checked_out;
mod parse_partial_paths;
mod parse_working_copy_changes;
mod working_copy_changes;
mod is_usable_remote;
mod parse_push_urls;
mod parse_ref_values;
mod ref_value;
mod ref_value_reply;
mod index_record;
mod index_entry;
mod signature_verdict;
mod commit_signature;
mod parse_index_records;
mod parse_index_entries;
mod parse_commit_signature;
mod has_signature_header;
mod git_tracked_diff;
mod git_uncommitted_diff;
mod git_uncommitted_diff_as_stored;
mod git_untracked_entries;
mod git_working_tree_diff;
mod nested_pin;
mod parse_nested_pins;
mod parse_untracked_entries;
mod parse_tracked_entries;
mod git_sibling_working_copies;
mod git_stored_contents;
mod git_tracked_changes;
mod git_uncommitted_paths;
mod git_untracked_folders;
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
mod git_working_copy_root;
mod gitdir_target;
mod hash_ids_reply;
mod info_exclude_file;
mod is_option_like;
mod is_revision_id;
mod kind_of_mode;
mod mode_of;
mod line_range;
mod listed_entries;
mod optional_revision_reply;
mod own_repository;
mod parse_changes_status;
mod parse_name_status;
mod parse_object_batch;
mod parse_porcelain_status;
mod parse_revision_count;
mod parse_staged_entries;
mod parse_tree_listing;
mod parse_worktree_list;
mod path_content;
mod path_contents_at;
mod path_from_bytes;
#[cfg(any(test, target_os = "linux"))]
mod activity_from_proc_stats;
mod read_child_activity;
mod read_dot_git_entry;
mod release_tags_reply;
mod reply_bytes;
mod reply_error;
mod masked_args;
mod bounded_stop_notice;
mod masked_urls;
mod exit_signal;
mod run_failure;
mod reply_line;
mod reply_text;
mod reply_utf8_line;
mod revision;
mod revision_entry;
mod rule_files_in_order;
mod rule_files_reply;
mod user_home;
mod sibling_working_copy;
mod staged_listing;
mod status_paths;
mod stdin_path_line;
mod top_level_line;
mod tracked_entry;
mod unhashed_content;
mod uncommitted_path;
mod vcs;
mod vcs_hooks;
mod vcs_reads;
mod vcs_remotes;
mod vcs_working_copies;
mod vcs_writes;
mod vcs_error;
mod stop;
mod cancel_handle;
mod call_control;
mod call_scope;
mod locks_left_after;
mod vcs_error_display;
mod vcs_error_error;
mod vcs_failure;
mod vcs_failure_display;
mod vcs_failure_from_str;
mod vcs_failure_from_string;
mod vcs_failure_new;
mod revision_entry_kind;
mod revision_entry_new;
mod revision_entry_get_kind;
mod wait_bounded;
mod wait_until_stopped;
mod stop_failed_wait;
mod stop_git;
mod join_unless_stopped;
mod join_before;
mod join_given_up;
mod git_group;
mod git_stop;
#[cfg(windows)]
mod windows_job;
#[cfg(windows)]
mod windows_process_cpu;
mod work_tree_state;
mod working_copy_files;
mod commit_details;
mod git_commit_details;
mod git_commits_between;
mod git_first_parent_line;
mod git_is_ancestor;
mod git_merge_base;
mod git_change_identity;
mod git_run_fixed_diff;
mod git_series_comparison;
mod parse_patch_id;
mod is_full_revision_id;
mod parse_commit_details;
mod commit_object;
mod commit_headers;
mod parse_revision_lines;
mod person;
mod series_range;
mod tree_entry;
mod git_tree_entry;
mod parse_tree_entry;
mod ls_tree_record;
mod ls_tree_record_bytes;
mod git_bytes_only_reached_by;
mod hooks_folder;
mod git_hooks_folder;
mod git_message_trailers;
mod git_run_no_config;
mod run_folder;
mod parse_trailers;
mod listing;
mod git_listing_size;
mod system_version;
mod read_system_version;
mod git_system_version;
mod utf8_character_count;
mod operation_label;
mod is_allowed_label;
mod label_env;
mod ref_move;
mod expected;
mod move_refs_outcome;
mod update_refs_input;
mod check_full_ref_name;
mod check_full_revision_id;
mod is_at_expected;
mod git_move_refs;
mod git_put_on_branch;
mod person_env;
mod git_commit_tree;
mod commit_tree_refusals;
mod commit_tree_command;
mod commit_tree_id;
mod commit_tree_as_configured;
mod git_commit_tree_signed_if_configured;
mod git_commit_with_hooks_signed_if_configured;
mod git_write_blob;
mod git_message_with_trailers;
mod merge_outcome;
mod replay_outcome;
mod git_can_replay;
mod git_merge_trees;
mod git_replay_onto;
mod git_replay_usage;
mod read_merge_tree;
mod read_replay;
mod read_replay_usage;
mod replay_usage;
mod index_tree_outcome;
mod tree_with_paths_outcome;
mod tree_with_paths_refusal;
mod git_tree_with_paths;
mod tree_entry_at;
mod git_tree_of_entries;
mod refuse_tree_entries;
mod index_info_stdin;
mod refuse_tree_paths;
mod temp_index;
mod temp_index_seeded;
mod git_files_as_tree;
mod mark_outside_cone;
mod is_partial_copy;
mod exclude;
mod exclude_pathspec;
mod git_index_as_tree;
mod git_index_entries;
mod git_commit_signature;
mod git_is_sparse;
mod git_tracks_path;
mod git_ignore_rule_files_by_role;
mod git_worktree_link;
mod ignore_rule_file;
mod ignore_role;
mod worktree_link;
mod first_line;
mod normalize_by_name;
mod common_dir;
mod gitdir_first_line;
mod index_has_skip_worktree;
mod repository_hash_length;
mod extensions_value;
mod ignore_pattern;
mod parse_ignore_file;
mod glob_matches;
mod star_run;
mod bracket_posix_class;
mod ignore_verdict;
mod sparse_query_path;
mod cannot_read;
mod check_usable_path;
mod own_git_dir;
mod git_folder_ignored_files;
mod ignore_level;
mod read_ignore_level;
mod levels_exclude;
mod folder_entries;
mod holds_git;
mod git_folder_ignored_folders;
mod walk_ignored_root;
mod git_sparse_leaves_out;
mod git_head_watch_paths;
mod file_kind_settings;
mod read_file_kind_settings;
mod git_file_kind_settings;
mod config_scope;
mod config_setting;
mod is_config_key;
mod parse_config_origin;
mod git_config_origin;
mod read_gpgsign;
mod git_commit_gpgsign;
mod head_target;
mod read_head_target;
mod reftable_refs;
mod read_unmerged_paths;
mod reply_tree_id;
mod move_outcome;
mod git_set_index;
mod git_set_index_file;
mod git_write_paths_from;
mod prefetch_missing_blobs;
mod listed_blob_ids;
mod batch_check_missing;
mod parse_promisor_remote;
mod git_fill_working_copy;
mod git_check_tree;
mod git_move_working_copy;
mod git_move_refusal_paths;
mod read_move_refusal;
mod paths_in_the_way;
mod check_cone_paths;
mod git_make_empty_working_copy;
mod git_choose_paths;
mod git_add_paths;
mod git_remove_working_copy;
mod git_fill_through_own_index;
mod index_env_pairs;
mod private_index;
mod private_index_beside;
mod private_index_drop;
mod with_lock_suffix;
mod git_sparse_off;
mod refspec_side_check;
mod fetch_outcome;
mod fetch_ref_args;
mod classify_fetch_ref;
mod git_fetch_ref;
mod push_check;
mod ref_push;
mod push_refusal;
mod push_outcome;
mod push_refs_args;
mod push_record;
mod read_push_records;
mod git_push_refs;
mod push_tracking_refs;
mod ref_lock_paths;
mod git_run_lock_paths;
mod git_run_lock_paths_full;
mod git_pack_store;
pub use added_lines::AddedLines;
pub use call_control::CallControl;
pub use cancel_handle::CancelHandle;
pub use change_kind::ChangeKind;
pub use changed_path::ChangedPath;
pub use changes::Changes;
pub use changes_since::ChangesSince;
pub use checked_out::CheckedOut;
pub use commit_details::CommitDetails;
pub use commit_hook::CommitHook;
pub use commit_signature::CommitSignature;
pub use exclude::Exclude;
pub use expected::Expected;
pub use fetch_outcome::FetchOutcome;
pub use file_kind_settings::FileKindSettings;
pub use config_scope::ConfigScope;
pub use config_setting::ConfigSetting;
pub use git_env_policy::GitEnvPolicy;
pub use git_env_removed::git_env_removed;
pub use git_vcs::GitVcs;
pub use git_vcs_under::GitVcsUnder;
pub use hooked_commit::HookedCommit;
pub use signed_commit_outcome::SignedCommitOutcome;
pub use signed_hooked_commit::SignedHookedCommit;
pub use hooks_folder::HooksFolder;
pub use ignore_role::IgnoreRole;
pub use ignore_rule_file::IgnoreRuleFile;
pub use index_entry::IndexEntry;
pub use index_tree_outcome::IndexTreeOutcome;
pub use line_range::LineRange;
pub use listing::Listing;
pub use merge_outcome::MergeOutcome;
pub use move_outcome::MoveOutcome;
pub use move_refs_outcome::MoveRefsOutcome;
pub use nested_pin::NestedPin;
pub use operation_label::OperationLabel;
pub use own_repository::OwnRepository;
pub use path_content::PathContent;
pub use person::Person;
pub use push_check::PushCheck;
pub use push_outcome::PushOutcome;
pub use push_refusal::PushRefusal;
pub use ref_move::RefMove;
pub use ref_push::RefPush;
pub use ref_value::RefValue;
pub use replay_outcome::ReplayOutcome;
pub use revision::Revision;
pub use revision_entry::RevisionEntry;
pub use revision_entry_kind::RevisionEntryKind;
pub use series_range::SeriesRange;
pub use sibling_working_copy::SiblingWorkingCopy;
pub use signature_verdict::SignatureVerdict;
pub use stop::Stop;
pub use system_version::SystemVersion;
pub use tracked_entry::TrackedEntry;
pub use tree_entry::TreeEntry;
pub use tree_entry_at::TreeEntryAt;
pub use tree_with_paths_outcome::TreeWithPathsOutcome;
pub use tree_with_paths_refusal::TreeWithPathsRefusal;
pub use uncommitted_path::UncommittedPath;
pub use vcs::Vcs;
pub use vcs_hooks::VcsHooks;
pub use vcs_reads::VcsReads;
pub use vcs_remotes::VcsRemotes;
pub use vcs_working_copies::VcsWorkingCopies;
pub use vcs_writes::VcsWrites;
pub use vcs_error::VcsError;
pub use vcs_failure::VcsFailure;
pub use work_tree_state::WorkTreeState;
pub use working_copy_changes::WorkingCopyChanges;
pub use working_copy_files::WorkingCopyFiles;
pub use worktree_link::WorktreeLink;
use child_activity::ChildActivity;
use child_is_working::child_is_working;
use git_env_removes::git_env_removes;
use read_child_activity::read_child_activity;
use wait_bounded::wait_bounded;
#[cfg(test)]
mod gitdir_target_tests;
#[cfg(test)]
mod test_temp_dir;
#[cfg(all(test, any(unix, windows)))]
mod stop_test_deadlines;
#[cfg(all(test, any(unix, windows)))]
mod stop_test_repo;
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
mod parse_tree_entry_tests;
#[cfg(test)]
mod ls_tree_record_tests;
#[cfg(test)]
mod ls_tree_record_bytes_tests;
#[cfg(test)]
mod git_bytes_only_reached_by_tests;
#[cfg(test)]
mod parse_patch_id_tests;
#[cfg(test)]
mod is_full_revision_id_tests;
#[cfg(test)]
mod parse_commit_details_tests;
#[cfg(test)]
mod commit_object_tests;
#[cfg(test)]
mod commit_headers_tests;
#[cfg(test)]
mod parse_revision_lines_tests;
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
mod is_usable_remote_tests;
#[cfg(test)]
mod parse_push_urls_tests;
#[cfg(test)]
mod parse_trailers_tests;
#[cfg(test)]
mod parse_ref_values_tests;
#[cfg(test)]
mod ref_value_reply_tests;
#[cfg(test)]
mod parse_checked_out_tests;
#[cfg(test)]
mod parse_partial_paths_tests;
#[cfg(test)]
mod parse_working_copy_changes_tests;
#[cfg(test)]
mod git_make_working_copy_at_tests;
#[cfg(test)]
mod parse_tracked_entries_tests;
#[cfg(test)]
mod parse_nested_pins_tests;
#[cfg(test)]
mod parse_index_records_tests;
#[cfg(test)]
mod parse_index_entries_tests;
#[cfg(test)]
mod parse_commit_signature_tests;
#[cfg(test)]
mod has_signature_header_tests;
#[cfg(test)]
mod first_line_tests;
#[cfg(test)]
mod normalize_by_name_tests;
#[cfg(test)]
mod common_dir_tests;
#[cfg(test)]
mod gitdir_first_line_tests;
#[cfg(test)]
mod index_has_skip_worktree_tests;
#[cfg(test)]
mod repository_hash_length_tests;
#[cfg(test)]
mod extensions_value_tests;
#[cfg(test)]
mod parse_ignore_file_tests;
#[cfg(test)]
mod glob_matches_tests;
#[cfg(test)]
mod star_run_tests;
#[cfg(test)]
mod bracket_posix_class_tests;
#[cfg(test)]
mod ignore_verdict_tests;
#[cfg(test)]
mod levels_exclude_tests;
#[cfg(test)]
mod sparse_query_path_tests;
#[cfg(test)]
mod cannot_read_tests;
#[cfg(test)]
mod check_usable_path_tests;
#[cfg(test)]
mod read_head_target_tests;
#[cfg(test)]
mod reftable_refs_tests;
#[cfg(test)]
mod parse_untracked_entries_tests;
#[cfg(test)]
mod git_working_tree_diff_tests;
#[cfg(test)]
mod git_record_nested_repository_tests;
#[cfg(test)]
mod git_track_paths_with_kinds_tests;
#[cfg(test)]
mod git_program_tests;
#[cfg(test)]
mod git_commit_index_tests;
#[cfg(test)]
mod git_commit_with_hooks_tests;
#[cfg(test)]
mod exit_error_with_stdout_tests;
#[cfg(test)]
mod git_copy_repository_at_tests;
#[cfg(test)]
mod stdin_path_line_tests;
#[cfg(test)]
mod hash_ids_reply_tests;
#[cfg(test)]
#[path = "unhashed_content_tests.rs"]
mod unhashed_content_integration;
#[cfg(test)]
mod child_activity_tests;
#[cfg(test)]
mod child_is_working_tests;
#[cfg(test)]
mod counted_read_tests;
#[cfg(test)]
mod activity_from_proc_stats_tests;
#[cfg(test)]
mod git_env_policy_tests;
#[cfg(test)]
mod git_changed_between_tests;
#[cfg(test)]
mod git_revision_distance_tests;
#[cfg(test)]
mod listed_entries_tests;
#[cfg(test)]
mod parse_revision_count_tests;
#[cfg(test)]
mod release_tags_reply_tests;
#[cfg(test)]
mod info_exclude_file_tests;
#[cfg(test)]
#[path = "read_dot_git_entry_tests.rs"]
mod read_dot_git_entry_integration;
#[cfg(test)]
mod rule_files_in_order_tests;
#[cfg(test)]
mod rule_files_reply_tests;
#[cfg(test)]
mod user_home_tests;
#[cfg(test)]
mod git_env_removes_tests;
#[cfg(test)]
mod git_env_sets_tests;
#[cfg(test)]
mod git_limit_bounds_tests;
#[cfg(test)]
mod git_slot_count_tests;
#[cfg(test)]
mod git_slot_folder_tests;
#[cfg(test)]
mod git_slot_order_tests;
#[cfg(test)]
mod read_git_slot_token_tests;
#[cfg(test)]
mod try_take_place_tests;
#[cfg(test)]
mod in_process_place_drop_tests;
#[cfg(all(test, unix))]
mod is_private_slot_folder_tests;
#[cfg(all(test, unix))]
mod is_private_slot_file_tests;
#[cfg(test)]
mod git_vcs_default_tests;
#[cfg(test)]
mod is_revision_id_tests;
#[cfg(test)]
mod kind_of_mode_tests;
#[cfg(test)]
mod mode_of_tests;
#[cfg(test)]
mod parse_name_status_tests;
#[cfg(test)]
mod parse_porcelain_status_tests;
#[cfg(test)]
mod parse_staged_entries_tests;
#[cfg(test)]
mod parse_worktree_list_tests;
#[cfg(test)]
mod read_file_kind_settings_tests;
#[cfg(test)]
mod parse_config_origin_tests;
#[cfg(test)]
mod is_config_key_tests;
#[cfg(test)]
mod read_gpgsign_tests;
#[cfg(test)]
mod reply_error_tests;
#[cfg(test)]
mod not_a_folder_tests;
#[cfg(test)]
mod bounded_stop_notice_tests;
#[cfg(test)]
mod masked_args_tests;
#[cfg(test)]
mod masked_urls_tests;
#[cfg(all(test, unix))]
mod exit_signal_tests;
#[cfg(all(test, unix))]
mod git_reply_from_tests;
#[cfg(all(test, unix))]
mod run_failure_tests;
#[cfg(all(test, unix))]
mod git_read_failure_tests;
#[cfg(test)]
mod reply_line_tests;
#[cfg(test)]
mod reply_text_tests;
#[cfg(test)]
mod reply_utf8_line_tests;
#[cfg(test)]
mod vcs_error_display_tests;
#[cfg(test)]
mod cancel_handle_tests;
#[cfg(test)]
mod call_control_tests;
#[cfg(test)]
mod call_scope_tests;
#[cfg(test)]
mod locks_left_after_tests;
#[cfg(test)]
mod git_vcs_under_run_tests;
#[cfg(test)]
mod vcs_failure_display_tests;
#[cfg(test)]
mod vcs_failure_from_str_tests;
#[cfg(test)]
mod vcs_failure_from_string_tests;
#[cfg(test)]
mod vcs_failure_new_tests;
#[cfg(test)]
mod revision_entry_new_tests;
#[cfg(test)]
mod git_env_removed_tests;
#[cfg(test)]
mod is_option_like_tests;
#[cfg(test)]
mod optional_revision_reply_tests;
#[cfg(test)]
mod parse_changes_status_tests;
#[cfg(test)]
mod file_at_revision_reply_tests;
#[cfg(test)]
mod git_file_at_revision_tests;
#[cfg(test)]
mod file_bytes_at_revision_reply_tests;
#[cfg(test)]
mod git_file_bytes_at_revision_tests;
#[cfg(test)]
mod git_added_lines_tests;
#[cfg(test)]
mod parse_added_lines_tests;
#[cfg(test)]
mod parse_hunk_header_tests;
#[cfg(test)]
mod unquote_c_path_tests;
#[cfg(test)]
mod git_listing_size_tests;
#[cfg(test)]
mod read_system_version_tests;
#[cfg(test)]
mod utf8_character_count_tests;
#[cfg(test)]
mod is_allowed_label_tests;
#[cfg(test)]
mod label_env_tests;
#[cfg(test)]
mod update_refs_input_tests;
#[cfg(test)]
mod check_full_ref_name_tests;
#[cfg(test)]
mod check_full_revision_id_tests;
#[cfg(test)]
mod is_at_expected_tests;
#[cfg(test)]
mod git_move_refs_tests;
#[cfg(test)]
mod git_put_on_branch_tests;
#[cfg(test)]
mod person_env_tests;
#[cfg(test)]
mod git_commit_tree_tests;
#[cfg(test)]
mod commit_tree_refusals_tests;
#[cfg(test)]
mod commit_tree_command_tests;
#[cfg(test)]
mod commit_tree_id_tests;
#[cfg(test)]
mod git_commit_tree_signed_if_configured_tests;
#[cfg(test)]
mod git_commit_with_hooks_signed_if_configured_tests;
#[cfg(test)]
mod git_merge_trees_tests;
#[cfg(test)]
mod git_replay_onto_tests;
#[cfg(test)]
mod read_merge_tree_tests;
#[cfg(test)]
mod read_replay_tests;
#[cfg(test)]
mod read_replay_usage_tests;
#[cfg(test)]
mod git_tree_with_paths_tests;
#[cfg(test)]
mod index_info_stdin_tests;
#[cfg(test)]
mod refuse_tree_paths_tests;
#[cfg(test)]
mod refuse_tree_entries_tests;
#[cfg(test)]
mod git_message_with_trailers_tests;
#[cfg(test)]
mod git_files_at_revision_tests;
#[cfg(test)]
mod parse_tree_listing_tests;
#[cfg(test)]
mod git_stored_contents_tests;
#[cfg(test)]
mod parse_object_batch_tests;
#[cfg(test)]
mod top_level_line_tests;
#[cfg(test)]
mod status_paths_tests;
#[cfg(test)]
mod fork_path_order_tests;
#[cfg(test)]
mod reply_bytes_tests;
#[cfg(test)]
mod path_from_bytes_tests;
#[cfg(test)]
mod git_files_as_tree_tests;
#[cfg(test)] mod exclude_pathspec_tests;
#[cfg(test)]
mod read_unmerged_paths_tests;
#[cfg(test)]
mod reply_tree_id_tests;
#[cfg(test)]
mod git_set_index_tests;
#[cfg(test)]
mod git_write_paths_from_tests;
#[cfg(test)]
mod listed_blob_ids_tests;
#[cfg(test)]
mod batch_check_missing_tests;
#[cfg(test)]
mod parse_promisor_remote_tests;
#[cfg(test)]
mod git_check_tree_tests;
#[cfg(test)]
mod git_move_working_copy_tests;
#[cfg(test)]
mod read_move_refusal_tests;
#[cfg(test)]
mod paths_in_the_way_tests;
#[cfg(test)]
mod check_cone_paths_tests;
#[cfg(test)]
mod git_make_empty_working_copy_tests;
#[cfg(test)]
mod git_choose_paths_tests;
#[cfg(test)]
mod git_add_paths_tests;
#[cfg(test)]
mod git_remove_working_copy_tests;
#[cfg(test)]
mod refspec_side_check_tests;
#[cfg(test)]
mod fetch_ref_args_tests;
#[cfg(test)]
mod classify_fetch_ref_tests;
#[cfg(test)]
mod git_fetch_ref_tests;
#[cfg(test)]
mod push_refs_args_tests;
#[cfg(test)]
mod push_record_tests;
#[cfg(test)]
mod read_push_records_tests;
#[cfg(test)]
mod git_push_refs_tests;
#[cfg(test)]
mod push_tracking_refs_tests;
#[cfg(test)]
mod ref_lock_paths_tests;
#[cfg(test)]
mod index_env_pairs_tests;
#[cfg(test)]
mod with_lock_suffix_tests;
#[cfg(test)]
#[path = "git_run_tests.rs"]
mod git_run_integration;
#[cfg(test)]
mod git_slot_wait_tests;
#[cfg(test)]
mod start_retry_tests;
#[cfg(test)]
#[path = "join_unless_stopped_tests.rs"]
mod join_unless_stopped_integration;
#[cfg(test)]
#[path = "join_before_tests.rs"]
mod join_before_integration;
#[cfg(test)]
mod join_given_up_tests;
#[cfg(test)]
#[path = "wait_bounded_tests.rs"]
mod wait_bounded_integration;
#[cfg(all(test, unix))]
#[path = "git_run_signing_tests.rs"]
mod git_run_signing_integration;
#[cfg(all(test, unix))]
#[path = "ref_writes_unlimited_tests.rs"]
mod ref_writes_unlimited_integration;
#[cfg(test)]
#[path = "read_child_activity_tests.rs"]
mod read_child_activity_integration;
#[cfg(test)]
#[path = "git_stop_tests.rs"]
mod git_stop_integration;
#[cfg(test)]
#[path = "git_stop_windows_tests.rs"]
mod git_stop_windows_integration;
#[cfg(test)]
#[path = "stop_failed_wait_tests.rs"]
mod stop_failed_wait_integration;
#[cfg(test)]
#[path = "take_git_slot_tests.rs"]
mod take_git_slot_integration;
#[cfg(test)]
#[path = "wait_until_stopped_tests.rs"]
mod wait_until_stopped_integration;
