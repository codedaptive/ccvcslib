mod child_is_working;
mod file_at_revision_reply;
mod parse_added_lines;
mod parse_hunk_header;
mod unquote_c_path;
mod fork_path_order;
mod git_env_removed;
mod git_env_removes;
mod git_env_sets;
mod git_env_stored;
mod git_read_config;
mod git_read_env;
mod git_slot_count;
mod git_slot_folder;
#[cfg(unix)]
mod is_private_slot_file;
mod git_slot_order;
mod git_slot_in_process;
mod git_slot_var;
mod read_git_slot_token;
mod try_take_place;
mod not_a_folder;
mod git_no_hooks;
mod git_person_vars;
mod parse_checked_out;
mod parse_partial_paths;
mod parse_working_copy_changes;
mod is_usable_remote;
mod parse_push_urls;
mod parse_ref_values;
mod parse_index_records;
mod parse_index_entries;
mod parse_commit_signature;
mod has_signature_header;
mod parse_nested_pins;
mod parse_untracked_entries;
mod parse_tracked_entries;
mod gitdir_target;
mod hash_ids_reply;
mod info_exclude_file;
mod is_option_like;
mod is_revision_id;
mod kind_of_mode;
mod mode_of;
mod listed_entries;
mod parse_changes_status;
mod parse_name_status;
mod parse_object_batch;
mod parse_porcelain_status;
mod parse_revision_count;
mod parse_staged_entries;
mod parse_tree_listing;
mod parse_worktree_list;
mod path_from_bytes;
#[cfg(any(test, target_os = "linux"))]
mod activity_from_proc_stats;
mod masked_args;
mod bounded_stop_notice;
mod exit_signal;
mod run_failure;
mod rule_files_in_order;
mod user_home;
mod status_paths;
mod stdin_path_line;
mod top_level_line;
mod parse_patch_id;
mod is_full_revision_id;
mod parse_commit_details;
mod commit_object;
mod commit_headers;
mod parse_revision_lines;
mod parse_tree_entry;
mod ls_tree_record;
mod ls_tree_record_bytes;
mod parse_trailers;
mod read_system_version;
mod utf8_character_count;
mod is_allowed_label;
mod label_env;
mod update_refs_input;
mod check_full_ref_name;
mod check_full_revision_id;
mod is_at_expected;
mod person_env;
mod commit_tree_refusals;
mod commit_tree_command;
mod refuse_tree_entries;
mod index_info_stdin;
mod refuse_tree_paths;
mod exclude_pathspec;
mod first_line;
mod normalize_by_name;
mod common_dir;
mod gitdir_first_line;
mod index_has_skip_worktree;
mod repository_hash_length;
mod extensions_value;
mod parse_ignore_file;
mod glob_matches;
mod star_run;
mod bracket_posix_class;
mod ignore_verdict;
mod sparse_query_path;
mod cannot_read;
mod check_usable_path;
mod levels_exclude;
mod read_file_kind_settings;
mod is_config_key;
mod parse_config_origin;
mod read_gpgsign;
mod read_head_target;
mod reftable_refs;
mod read_unmerged_paths;
mod listed_blob_ids;
mod batch_check_missing;
mod parse_promisor_remote;
mod read_move_refusal;
mod paths_in_the_way;
mod check_cone_paths;
mod index_env_pairs;
mod with_lock_suffix;
mod refspec_side_check;
mod fetch_ref_args;
mod push_refs_args;
mod push_record;
mod read_remote_messages;
mod push_tracking_refs;
mod ref_lock_paths;
#[cfg(test)]
mod gitdir_target_tests;
#[cfg(test)]
mod parse_tree_entry_tests;
#[cfg(test)]
mod ls_tree_record_tests;
#[cfg(test)]
mod ls_tree_record_bytes_tests;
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
mod is_usable_remote_tests;
#[cfg(test)]
mod parse_push_urls_tests;
#[cfg(test)]
mod parse_trailers_tests;
#[cfg(test)]
mod parse_ref_values_tests;
#[cfg(test)]
mod parse_checked_out_tests;
#[cfg(test)]
mod parse_partial_paths_tests;
#[cfg(test)]
mod parse_working_copy_changes_tests;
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
mod stdin_path_line_tests;
#[cfg(test)]
mod hash_ids_reply_tests;
#[cfg(test)]
mod child_is_working_tests;
#[cfg(test)]
mod activity_from_proc_stats_tests;
#[cfg(test)]
mod listed_entries_tests;
#[cfg(test)]
mod parse_revision_count_tests;
#[cfg(test)]
mod info_exclude_file_tests;
#[cfg(test)]
mod rule_files_in_order_tests;
#[cfg(test)]
mod user_home_tests;
#[cfg(test)]
mod git_env_removes_tests;
#[cfg(test)]
mod git_env_sets_tests;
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
#[cfg(all(test, unix))]
mod is_private_slot_file_tests;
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
mod not_a_folder_tests;
#[cfg(test)]
mod bounded_stop_notice_tests;
#[cfg(test)]
mod masked_args_tests;
#[cfg(all(test, unix))]
mod exit_signal_tests;
#[cfg(all(test, unix))]
mod run_failure_tests;
#[cfg(test)]
mod git_env_removed_tests;
#[cfg(test)]
mod is_option_like_tests;
#[cfg(test)]
mod parse_changes_status_tests;
#[cfg(test)]
mod file_at_revision_reply_tests;
#[cfg(test)]
mod parse_added_lines_tests;
#[cfg(test)]
mod parse_hunk_header_tests;
#[cfg(test)]
mod unquote_c_path_tests;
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
mod person_env_tests;
#[cfg(test)]
mod commit_tree_refusals_tests;
#[cfg(test)]
mod commit_tree_command_tests;
#[cfg(test)]
mod index_info_stdin_tests;
#[cfg(test)]
mod refuse_tree_paths_tests;
#[cfg(test)]
mod refuse_tree_entries_tests;
#[cfg(test)]
mod parse_tree_listing_tests;
#[cfg(test)]
mod parse_object_batch_tests;
#[cfg(test)]
mod top_level_line_tests;
#[cfg(test)]
mod status_paths_tests;
#[cfg(test)]
mod fork_path_order_tests;
#[cfg(test)]
mod path_from_bytes_tests;
#[cfg(test)]
mod exclude_pathspec_tests;
#[cfg(test)]
mod read_unmerged_paths_tests;
#[cfg(test)]
mod listed_blob_ids_tests;
#[cfg(test)]
mod batch_check_missing_tests;
#[cfg(test)]
mod parse_promisor_remote_tests;
#[cfg(test)]
mod read_move_refusal_tests;
#[cfg(test)]
mod paths_in_the_way_tests;
#[cfg(test)]
mod check_cone_paths_tests;
#[cfg(test)]
mod refspec_side_check_tests;
#[cfg(test)]
mod fetch_ref_args_tests;
#[cfg(test)]
mod push_refs_args_tests;
#[cfg(test)]
mod push_record_tests;
#[cfg(test)]
mod read_remote_messages_tests;
#[cfg(test)]
mod push_tracking_refs_tests;
#[cfg(test)]
mod ref_lock_paths_tests;
#[cfg(test)]
mod index_env_pairs_tests;
#[cfg(test)]
mod with_lock_suffix_tests;
use git_env_removes::git_env_removes;
#[cfg(any(test, target_os = "linux"))]
pub use activity_from_proc_stats::activity_from_proc_stats;
pub use batch_check_missing::batch_check_missing;
pub use bounded_stop_notice::bounded_stop_notice;
pub use cannot_read::cannot_read;
pub use check_cone_paths::check_cone_paths;
pub use check_full_ref_name::check_full_ref_name;
pub use check_full_revision_id::check_full_revision_id;
pub use check_usable_path::check_usable_path;
pub use child_is_working::child_is_working;
pub use commit_object::commit_object;
pub use commit_tree_command::commit_tree_command;
pub use commit_tree_refusals::commit_tree_refusals;
pub use common_dir::common_dir;
pub use exclude_pathspec::exclude_pathspec;
pub use exit_signal::exit_signal;
pub use fetch_ref_args::fetch_ref_args;
pub use file_at_revision_reply::file_at_revision_reply;
pub use fork_path_order::fork_path_order;
pub use git_env_removed::git_env_removed;
pub use git_env_sets::git_env_sets;
pub use git_env_stored::GIT_ENV_STORED;
pub use git_no_hooks::GIT_NO_HOOKS;
pub use git_read_config::GIT_READ_CONFIG;
pub use git_read_env::GIT_READ_ENV;
pub use git_slot_count::git_slot_count;
pub use git_slot_folder::git_slot_folder;
pub use git_slot_in_process::GIT_SLOT_IN_PROCESS;
pub use git_slot_order::git_slot_order;
pub use git_slot_var::GIT_SLOT_VAR;
pub use gitdir_first_line::gitdir_first_line;
pub use gitdir_target::gitdir_target;
pub use has_signature_header::has_signature_header;
pub use hash_ids_reply::hash_ids_reply;
pub use ignore_verdict::ignore_verdict;
pub use index_env_pairs::index_env_pairs;
pub use index_has_skip_worktree::index_has_skip_worktree;
pub use index_info_stdin::index_info_stdin;
pub use info_exclude_file::info_exclude_file;
pub use is_at_expected::is_at_expected;
pub use is_config_key::is_config_key;
pub use is_full_revision_id::is_full_revision_id;
pub use is_option_like::is_option_like;
#[cfg(unix)]
pub use is_private_slot_file::is_private_slot_file;
pub use is_revision_id::is_revision_id;
pub use is_usable_remote::is_usable_remote;
pub use label_env::label_env;
pub use levels_exclude::levels_exclude;
pub use listed_blob_ids::listed_blob_ids;
pub use listed_entries::listed_entries;
pub use masked_args::masked_args;
pub use mode_of::mode_of;
pub use normalize_by_name::normalize_by_name;
pub use not_a_folder::not_a_folder;
pub use parse_added_lines::parse_added_lines;
pub use parse_changes_status::parse_changes_status;
pub use parse_checked_out::parse_checked_out;
pub use parse_commit_details::parse_commit_details;
pub use parse_commit_signature::parse_commit_signature;
pub use parse_config_origin::parse_config_origin;
pub use parse_ignore_file::parse_ignore_file;
pub use parse_index_entries::parse_index_entries;
pub use parse_index_records::parse_index_records;
pub use parse_name_status::parse_name_status;
pub use parse_nested_pins::parse_nested_pins;
pub use parse_object_batch::parse_object_batch;
pub use parse_partial_paths::parse_partial_paths;
pub use parse_patch_id::parse_patch_id;
pub use parse_porcelain_status::parse_porcelain_status;
pub use parse_promisor_remote::parse_promisor_remote;
pub use parse_push_urls::parse_push_urls;
pub use parse_ref_values::parse_ref_values;
pub use parse_revision_count::parse_revision_count;
pub use parse_revision_lines::parse_revision_lines;
pub use parse_staged_entries::parse_staged_entries;
pub use parse_tracked_entries::parse_tracked_entries;
pub use parse_trailers::parse_trailers;
pub use parse_tree_entry::parse_tree_entry;
pub use parse_tree_listing::parse_tree_listing;
pub use parse_untracked_entries::parse_untracked_entries;
pub use parse_working_copy_changes::parse_working_copy_changes;
pub use parse_worktree_list::parse_worktree_list;
pub use path_from_bytes::path_from_bytes;
pub use paths_in_the_way::paths_in_the_way;
pub use push_record::push_record;
pub use push_refs_args::push_refs_args;
pub use push_tracking_refs::push_tracking_refs;
pub use read_file_kind_settings::read_file_kind_settings;
pub use read_git_slot_token::read_git_slot_token;
pub use read_gpgsign::read_gpgsign;
pub use read_head_target::read_head_target;
pub use read_move_refusal::read_move_refusal;
pub use read_remote_messages::read_remote_messages;
pub use read_system_version::read_system_version;
pub use read_unmerged_paths::read_unmerged_paths;
pub use ref_lock_paths::ref_lock_paths;
pub use reftable_refs::reftable_refs;
pub use refuse_tree_entries::refuse_tree_entries;
pub use refuse_tree_paths::refuse_tree_paths;
pub use repository_hash_length::repository_hash_length;
pub use rule_files_in_order::rule_files_in_order;
pub use run_failure::run_failure;
pub use sparse_query_path::sparse_query_path;
pub use status_paths::status_paths;
pub use stdin_path_line::stdin_path_line;
pub use top_level_line::top_level_line;
pub use try_take_place::try_take_place;
pub use update_refs_input::update_refs_input;
pub use user_home::user_home;
pub use utf8_character_count::utf8_character_count;
pub use with_lock_suffix::with_lock_suffix;
