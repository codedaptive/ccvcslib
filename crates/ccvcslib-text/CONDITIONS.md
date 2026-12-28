## activity_from_proc_stats
- Adds leader user and system CPU time with saturation. `activity_from_proc_stats_tests.rs::activity_from_proc_stats_reads_cpu_from_the_leader_and_runnable_from_any_task`
- Handles spaces and parentheses in process names. `activity_from_proc_stats_tests.rs::activity_from_proc_stats_reads_cpu_from_the_leader_and_runnable_from_any_task`
- Reports runnable if the leader or any task has state R. `activity_from_proc_stats_tests.rs::activity_from_proc_stats_reads_cpu_from_the_leader_and_runnable_from_any_task`
- Skips malformed task readings. `activity_from_proc_stats_tests.rs::activity_from_proc_stats_reads_cpu_from_the_leader_and_runnable_from_any_task`
- Returns no reading for malformed leader statistics. `activity_from_proc_stats_tests.rs::activity_from_proc_stats_reads_cpu_from_the_leader_and_runnable_from_any_task`

## batch_check_record
- Reads one `--batch-check -Z` record: `<id> <type> <size>` as the type and size, and `<name> missing` as None. `batch_check_record_tests.rs::batch_check_record_reads_exactly_one_nul_terminated_answer`
- Reads `<id> submodule` (a gitlink whose commit is absent) as type `submodule` with size 0. `batch_check_record_tests.rs::batch_check_record_reads_exactly_one_nul_terminated_answer`
- Answers anything else `Failed("cat-file: unreadable record")`. `batch_check_record_tests.rs::batch_check_record_reads_exactly_one_nul_terminated_answer`

## batch_check_missing
- Lists missing IDs in reply order. `batch_check_missing_tests.rs::batch_check_missing_names_the_missing_ids`
- Omits present objects. `batch_check_missing_tests.rs::batch_check_missing_names_the_missing_ids`
- Returns an empty list for empty output. `batch_check_missing_tests.rs::batch_check_missing_names_the_missing_ids`

## bounded_stop_notice
- Masks URL credentials in command arguments. `bounded_stop_notice_tests.rs::bounded_stop_notice_names_the_bound_that_fired`
- Names the working folder and the stall limit when the stall bound fired: `stuck for <stall> s.` `bounded_stop_notice_tests.rs::bounded_stop_notice_names_the_bound_that_fired`
- Names the working folder and the runtime cap when the cap fired: `running for <cap> s.` `bounded_stop_notice_tests.rs::bounded_stop_notice_names_the_bound_that_fired`

## bracket_posix_class
- Matches POSIX classes and advances past the class. `bracket_posix_class_tests.rs::bracket_posix_class_reads_a_colon_class_item`
- Treats ordinary bracket items literally. `bracket_posix_class_tests.rs::bracket_posix_class_reads_a_colon_class_item`
- Rejects unknown or unterminated classes. `bracket_posix_class_tests.rs::bracket_posix_class_reads_a_colon_class_item`

## cannot_read
- Names the unreadable path and the underlying error. `cannot_read_tests.rs::cannot_read_names_the_path_and_the_error`

## check_cone_paths
- Accepts nested names and internal dashes. `check_cone_paths_tests.rs::check_cone_paths_refuses_the_first_unusable_path`
- Rejects empty or dash-led paths. `check_cone_paths_tests.rs::check_cone_paths_refuses_the_first_unusable_path`
- Rejects NUL and line breaks. `check_cone_paths_tests.rs::check_cone_paths_refuses_the_first_unusable_path`
- Reports the first unusable path. `check_cone_paths_tests.rs::check_cone_paths_refuses_the_first_unusable_path`

## check_full_ref_name
- Requires the refs/ prefix. `check_full_ref_name_tests.rs::check_full_ref_name_refuses_what_git_may_not_get`
- Rejects NUL and line breaks with the offending name escaped. `check_full_ref_name_tests.rs::check_full_ref_name_refuses_what_git_may_not_get`

## short_branch_name
- Returns the name after refs/heads/. `short_branch_name_tests.rs::short_branch_name_keeps_only_a_branch_ref`
- Refuses a name check_full_ref_name refuses. `short_branch_name_tests.rs::short_branch_name_keeps_only_a_branch_ref`
- Refuses a non-branch ref, an empty short name and an option-like short name with "not a branch ref". `short_branch_name_tests.rs::short_branch_name_keeps_only_a_branch_ref`

## check_full_revision_id
- Accepts 40 or 64 hexadecimal digits regardless of case. `check_full_revision_id_tests.rs::check_full_revision_id_refuses_all_but_a_full_id`
- Rejects incorrect lengths. `check_full_revision_id_tests.rs::check_full_revision_id_refuses_all_but_a_full_id`
- Rejects nonhexadecimal characters. `check_full_revision_id_tests.rs::check_full_revision_id_refuses_all_but_a_full_id`

## check_usable_path
- Accepts a relative tree path. `check_usable_path_tests.rs::check_usable_path_takes_tree_paths_and_names_the_path_as_given`
- Rejects empty paths and NUL bytes. `check_usable_path_tests.rs::check_usable_path_takes_tree_paths_and_names_the_path_as_given`
- Rejects empty or parent components. `check_usable_path_tests.rs::check_usable_path_takes_tree_paths_and_names_the_path_as_given`
- Names the original path in refusals. `check_usable_path_tests.rs::check_usable_path_takes_tree_paths_and_names_the_path_as_given`

## child_is_working
- Treats unreadable activity as working. `child_is_working_tests.rs::a_child_is_working_when_runnable_or_its_cpu_or_output_grew_or_it_cannot_be_read`
- Treats a runnable child as working. `child_is_working_tests.rs::a_child_is_working_when_runnable_or_its_cpu_or_output_grew_or_it_cannot_be_read`
- Counts CPU growth as work. `child_is_working_tests.rs::a_child_is_working_when_runnable_or_its_cpu_or_output_grew_or_it_cannot_be_read`
- Counts output growth even on the first reading. `child_is_working_tests.rs::a_child_is_working_when_runnable_or_its_cpu_or_output_grew_or_it_cannot_be_read`
- Reports idle without progress or a runnable task. `child_is_working_tests.rs::a_child_is_working_when_runnable_or_its_cpu_or_output_grew_or_it_cannot_be_read`

## commit_headers
- Splits ordered headers at the first space. `commit_headers_tests.rs::commit_headers_splits_headers_and_message`
- Separates the message at the blank line. `commit_headers_tests.rs::commit_headers_splits_headers_and_message`
- Distinguishes an absent message from an empty one. `commit_headers_tests.rs::commit_headers_splits_headers_and_message`
- Gives continuation lines an empty key. `commit_headers_tests.rs::commit_headers_splits_headers_and_message`
- Rejects an unterminated header. `commit_headers_tests.rs::commit_headers_splits_headers_and_message`

## commit_object
- Returns the stored bytes for the requested commit. `commit_object_tests.rs::commit_object_returns_a_commits_stored_bytes_or_fails`
- Matches object IDs without regard to case. `commit_object_tests.rs::commit_object_returns_a_commits_stored_bytes_or_fails`
- Rejects missing objects, tags and trees. `commit_object_tests.rs::commit_object_returns_a_commits_stored_bytes_or_fails`
- Rejects mismatched IDs or truncated objects. `commit_object_tests.rs::commit_object_returns_a_commits_stored_bytes_or_fails`

## commit_tree_command
- Selects explicit signing or no signing. `commit_tree_command_tests.rs::commit_tree_command_builds_args_and_env`
- Passes parents in order before the stdin message and tree arguments. `commit_tree_command_tests.rs::commit_tree_command_builds_args_and_env`
- Disables replacements, grafts and advice. `commit_tree_command_tests.rs::commit_tree_command_builds_args_and_env`
- Sets supplied identities and clears absent ones. `commit_tree_command_tests.rs::commit_tree_command_builds_args_and_env`
- Rejects invalid author or committer details before execution. `commit_tree_command_tests.rs::commit_tree_command_builds_args_and_env`

## commit_tree_refusals
- Rejects short tree IDs. `commit_tree_refusals_tests.rs::commit_tree_refusals_refuses_each_input`
- Rejects short parent IDs. `commit_tree_refusals_tests.rs::commit_tree_refusals_refuses_each_input`
- Rejects NUL in the message. `commit_tree_refusals_tests.rs::commit_tree_refusals_refuses_each_input`
- Rejects malformed author or committer details without an exit status. `commit_tree_refusals_tests.rs::commit_tree_refusals_refuses_each_input`

## common_dir
- Resolves relative targets against the Git directory. `common_dir_tests.rs::common_dir_joins_the_first_line_to_the_git_dir_and_resolves_it_by_name`
- Uses an absolute target directly. `common_dir_tests.rs::common_dir_joins_the_first_line_to_the_git_dir_and_resolves_it_by_name`
- Removes dot components by name. `common_dir_tests.rs::common_dir_joins_the_first_line_to_the_git_dir_and_resolves_it_by_name`
- Drops trailing whitespace. `common_dir_tests.rs::common_dir_joins_the_first_line_to_the_git_dir_and_resolves_it_by_name`
- Returns no directory for an empty first line. `common_dir_tests.rs::common_dir_joins_the_first_line_to_the_git_dir_and_resolves_it_by_name`

## escaped_bytes
- Keeps ASCII `cafe` and multibyte UTF-8 `café` unchanged. `escaped_bytes_tests.rs::escaped_bytes_keeps_utf8_and_escapes_each_invalid_byte`
- Escapes invalid bytes in `caf\xe9`, `a\x80b` and `\xff` as lowercase hex, preserving surrounding text. `escaped_bytes_tests.rs::escaped_bytes_keeps_utf8_and_escapes_each_invalid_byte`
- Escapes both bytes of a truncated sequence separately as `x\xe2\x82`. `escaped_bytes_tests.rs::escaped_bytes_keeps_utf8_and_escapes_each_invalid_byte`

## exclude_pathspec
- Rejects empty, absolute or NUL-containing paths. `exclude_pathspec_tests.rs::exclude_pathspec_refuses_unusable_paths`
- Rejects empty, dot or parent components. `exclude_pathspec_tests.rs::exclude_pathspec_refuses_unusable_paths`
- Rejects backslashes on Windows. `exclude_pathspec_tests.rs::exclude_pathspec_refuses_a_backslash_on_windows`
- Matches folder contents at any depth. `exclude_pathspec_tests.rs::exclude_pathspec_forms_literal_patterns`
- Makes path exclusions literal. `exclude_pathspec_tests.rs::exclude_pathspec_forms_literal_patterns`
- Escapes glob metacharacters. `exclude_pathspec_tests.rs::exclude_pathspec_forms_literal_patterns`
- Escapes literal backslashes off Windows. `exclude_pathspec_tests.rs::exclude_pathspec_forms_literal_patterns`

## exit_signal
- Reports the terminating signal on Unix. `exit_signal_tests.rs::exit_signal_names_the_signal_only_when_one_ended_the_process`
- Returns no signal for ordinary exits. `exit_signal_tests.rs::exit_signal_names_the_signal_only_when_one_ended_the_process`

## extensions_value
- Reads the last matching extensions key without regard to case. `extensions_value_tests.rs::extensions_value_reads_the_last_setting_of_a_key`
- Ignores subsections and unrelated keys. `extensions_value_tests.rs::extensions_value_reads_the_last_setting_of_a_key`
- Handles quoted values and comments. `extensions_value_tests.rs::extensions_value_reads_the_last_setting_of_a_key`
- Returns no value for absent settings. `extensions_value_tests.rs::extensions_value_reads_the_last_setting_of_a_key`
- Rejects invalid UTF-8. `extensions_value_tests.rs::extensions_value_reads_the_last_setting_of_a_key`

## fetch_ref_args
- Fetches a single forced refspec after the remote. `fetch_ref_args_tests.rs::fetch_ref_args_refuses_first_then_names_one_forced_refspec`
- Disables tags, FETCH_HEAD, recursion, maintenance, pruning and commit graph writes. `fetch_ref_args_tests.rs::fetch_ref_args_refuses_first_then_names_one_forced_refspec`
- Clears the default refmap. `fetch_ref_args_tests.rs::fetch_ref_args_refuses_first_then_names_one_forced_refspec`
- Checks the remote before either ref. `fetch_ref_args_tests.rs::fetch_ref_args_refuses_first_then_names_one_forced_refspec`
- Requires full ref names on both sides. `fetch_ref_args_tests.rs::fetch_ref_args_refuses_first_then_names_one_forced_refspec`
- Rejects refspec syntax in either name. `fetch_ref_args_tests.rs::fetch_ref_args_refuses_first_then_names_one_forced_refspec`

## file_at_revision_reply
- Preserves text including whitespace. `file_at_revision_reply_tests.rs::file_at_revision_reply_preserves_text_and_whitespace`
- Replaces invalid UTF-8 lossily. `file_at_revision_reply_tests.rs::file_at_revision_reply_decodes_invalid_utf8_lossily`
- Rejects output above 64 MiB. `file_at_revision_reply_tests.rs::file_at_revision_reply_rejects_output_over_64_mib`
- Accepts exactly 64 MiB. `file_at_revision_reply_tests.rs::file_at_revision_reply_keeps_output_of_exactly_64_mib`

## first_line
- Reads only the first line even without a final LF. `first_line_tests.rs::first_line_reads_the_line_before_the_first_line_feed_trimmed_at_the_end`
- Trims trailing but not leading whitespace. `first_line_tests.rs::first_line_reads_the_line_before_the_first_line_feed_trimmed_at_the_end`
- Returns nothing for a blank line. `first_line_tests.rs::first_line_reads_the_line_before_the_first_line_feed_trimmed_at_the_end`
- Returns nothing for invalid UTF-8. `first_line_tests.rs::first_line_reads_the_line_before_the_first_line_feed_trimmed_at_the_end`

## fork_path_order
- Orders astral characters before high BMP characters by UTF-16 units. `fork_path_order_tests.rs::utf16_order_puts_an_astral_character_before_a_high_bmp_one`
- Breaks equal lossy decodings of invalid names by raw bytes. `fork_path_order_tests.rs::invalid_names_that_decode_alike_order_by_their_bytes`
- Breaks ties between invalid bytes and a real replacement character by bytes. `fork_path_order_tests.rs::an_invalid_name_and_a_real_replacement_character_tie_then_order_by_bytes`
- Compares identical byte strings as equal. `fork_path_order_tests.rs::equal_names_are_equal`
- Orders ASCII case and prefixes by code unit. `fork_path_order_tests.rs::plain_ascii_orders_by_code_unit`
- Sorts mixed ASCII, invalid and Unicode names in fork order. `fork_path_order_tests.rs::sorting_by_it_gives_the_fork_order`

## git_env_removed
- Returns selected environment names in input order. `git_env_removed_tests.rs::unit_e1_keeps_the_removed_names_in_the_order_given`
- Skips non-UTF-8 names. `git_env_removed_tests.rs::unit_e1_skips_a_name_that_is_not_utf8`
- Section 37: Hook removes GIT_COMMITTER_DATE and none of GIT_AUTHOR_NAME, GIT_AUTHOR_EMAIL, GIT_COMMITTER_NAME and GIT_COMMITTER_EMAIL, in any case. `git_env_removed_tests.rs::unit_e1_keeps_the_removed_names_in_the_order_given`

## git_env_removes
- Lifecycle removes repository and discovery overrides. `git_env_removes_tests.rs::lifecycle_removes_repository_history_shallow_config_prefix_and_pathspec_redirects`
- Lifecycle removes injected config and numbered pairs. `git_env_removes_tests.rs::lifecycle_removes_repository_history_shallow_config_prefix_and_pathspec_redirects`
- Lifecycle removes prefix and pathspec controls. `git_env_removes_tests.rs::lifecycle_removes_repository_history_shallow_config_prefix_and_pathspec_redirects`
- Lifecycle removes GIT_SHALLOW_FILE, GIT_SUPER_PREFIX, GIT_GRAFT_FILE and GIT_REPLACE_REF_BASE (section 37). `git_env_removes_tests.rs::lifecycle_removes_repository_history_shallow_config_prefix_and_pathspec_redirects`
- On macOS and Linux, Lifecycle compares those names with exact case and keeps other spellings (section 37). `git_env_removes_tests.rs::lifecycle_keeps_history_and_shallow_redirects_in_another_case`
- On Windows, Lifecycle removes those names in any case (section 37). `git_env_removes_tests.rs::lifecycle_removes_history_and_shallow_redirects_without_case`
- Lifecycle retains user config files. `git_env_removes_tests.rs::lifecycle_keeps_the_users_own_config_files_and_unrelated_variables`
- Lifecycle leaves unrelated names and malformed config suffixes alone. `git_env_removes_tests.rs::lifecycle_keeps_the_users_own_config_files_and_unrelated_variables`
- Hook filters Git overrides without regard to case. `git_env_removes_tests.rs::hook_keeps_the_exec_path_and_the_callers_identity`
- Hook removes author and committer dates. `git_env_removes_tests.rs::hook_keeps_the_exec_path_and_the_callers_identity`
- Hook keeps the executable path and caller names and emails. `git_env_removes_tests.rs::hook_keeps_the_exec_path_and_the_callers_identity`
- Hook keeps unrelated names. `git_env_removes_tests.rs::hook_keeps_the_exec_path_and_the_callers_identity`

## git_env_sets
- Both policies set the C locale. `git_env_sets_tests.rs::both_policies_set_the_locale_no_prompt_and_no_optional_locks`
- Both policies disable terminal prompts. `git_env_sets_tests.rs::both_policies_set_the_locale_no_prompt_and_no_optional_locks`
- Both policies disable optional locks. `git_env_sets_tests.rs::both_policies_set_the_locale_no_prompt_and_no_optional_locks`

## git_slot_count
- Uses the available CPU count up to eight. `git_slot_count_tests.rs::the_count_is_the_cpus_up_to_eight_and_eight_when_unread`
- Uses eight slots when the count is unknown. `git_slot_count_tests.rs::the_count_is_the_cpus_up_to_eight_and_eight_when_unread`

## git_slot_folder
- Includes the UID in the temporary slot directory name when available. `git_slot_folder_tests.rs::the_folder_carries_the_uid_when_there_is_one`
- Uses the unsuffixed directory without a UID. `git_slot_folder_tests.rs::the_folder_carries_the_uid_when_there_is_one`

## git_slot_order
- Starts at the process ID modulo the slot count. `git_slot_order_tests.rs::every_slot_once_from_the_pid_wrapping_and_none_for_no_slots`
- Visits each slot once with wraparound. `git_slot_order_tests.rs::every_slot_once_from_the_pid_wrapping_and_none_for_no_slots`
- Returns no entries for zero slots. `git_slot_order_tests.rs::every_slot_once_from_the_pid_wrapping_and_none_for_no_slots`

## gitdir_first_line
- Requires the exact gitdir prefix followed by a space on the first line. `gitdir_first_line_tests.rs::gitdir_first_line_reads_the_target_after_the_exact_prefix_on_the_first_line`
- Preserves extra leading spaces in the target. `gitdir_first_line_tests.rs::gitdir_first_line_reads_the_target_after_the_exact_prefix_on_the_first_line`
- Trims trailing whitespace from relative or absolute targets. `gitdir_first_line_tests.rs::gitdir_first_line_reads_the_target_after_the_exact_prefix_on_the_first_line`
- Returns nothing for an empty or invalid UTF-8 target. `gitdir_first_line_tests.rs::gitdir_first_line_reads_the_target_after_the_exact_prefix_on_the_first_line`

## gitdir_target
- Reads an absolute target. `gitdir_target_tests.rs::absolute_target`
- Trims a relative target on a later line. `gitdir_target_tests.rs::later_line_and_trimmed_target`
- Rejects a blank target. `gitdir_target_tests.rs::blank_target`
- Returns nothing without a pointer line. `gitdir_target_tests.rs::missing_line`
- Rejects an indented prefix. `gitdir_target_tests.rs::leading_space_does_not_match`
- Uses the first matching line. `gitdir_target_tests.rs::first_matching_line_wins`
- Allows whitespace to span a newline. `gitdir_target_tests.rs::whitespace_crosses_newline`
- Takes a following pointer line literally after a blank target. `gitdir_target_tests.rs::blank_line_consumes_next_gitdir_line`
- Returns nothing for whitespace through end of input. `gitdir_target_tests.rs::only_whitespace_to_end`
- Stops the target at CRLF. `gitdir_target_tests.rs::crlf_ends_target`
- Recognizes a line after CR. `gitdir_target_tests.rs::line_can_start_after_cr`
- Stops the target at CR. `gitdir_target_tests.rs::cr_ends_target`
- Preserves a leading next-line character. `gitdir_target_tests.rs::nel_is_not_whitespace`
- Recognizes a line after a Unicode line separator. `gitdir_target_tests.rs::line_can_start_after_line_separator`
- Recognizes a line after a Unicode paragraph separator. `gitdir_target_tests.rs::line_can_start_after_paragraph_separator`
- Stops at a Unicode line separator. `gitdir_target_tests.rs::line_separator_ends_target`
- Stops at a Unicode paragraph separator. `gitdir_target_tests.rs::paragraph_separator_ends_target`
- Preserves a trailing next-line character. `gitdir_target_tests.rs::nel_is_not_trimmed_at_end`
- Strips JavaScript whitespace including the byte order mark from both ends. `gitdir_target_tests.rs::all_javascript_whitespace_is_skipped_and_trimmed`

## glob_matches
- Matches the whole path case-sensitively. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`
- Allows a single star to match zero or more non-slash bytes. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`
- Matches one non-slash byte with a question mark. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`
- Matches bracket ranges and negated classes. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`
- Recognizes POSIX classes. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`
- Rejects malformed classes. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`
- Honors escaped metacharacters. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`
- Allows recursive double stars across directory boundaries. `glob_matches_tests.rs::glob_matches_follows_gits_wildmatch_with_pathname`

## has_signature_header
- Recognizes gpgsig and gpgsig-sha256 headers. `has_signature_header_tests.rs::has_signature_header_finds_only_a_gpgsig_header`
- Recognizes a bare signature key. `has_signature_header_tests.rs::has_signature_header_finds_only_a_gpgsig_header`
- Ignores similar keys, continuation lines and message text. `has_signature_header_tests.rs::has_signature_header_finds_only_a_gpgsig_header`
- Accepts headers with no message. `has_signature_header_tests.rs::has_signature_header_finds_only_a_gpgsig_header`
- Rejects unterminated headers. `has_signature_header_tests.rs::has_signature_header_finds_only_a_gpgsig_header`

## hash_ids_reply
- Keeps IDs in order without counting a final newline. `hash_ids_reply_tests.rs::zut_hash_ids_reply_accepts_two_lines_with_trailing_newline`
- Trims CRLF lines. `hash_ids_reply_tests.rs::zut_hash_ids_reply_trims_crlf_lines`
- Rejects too few IDs. `hash_ids_reply_tests.rs::zut_hash_ids_reply_rejects_one_fewer_line`
- Rejects too many IDs. `hash_ids_reply_tests.rs::zut_hash_ids_reply_rejects_one_extra_line`

## ignore_verdict
- Returns no verdict without a match. `ignore_verdict_tests.rs::ignore_verdict_takes_the_last_matching_pattern`
- Matches unanchored names at any depth. `ignore_verdict_tests.rs::ignore_verdict_takes_the_last_matching_pattern`
- Respects anchors relative to the rule directory. `ignore_verdict_tests.rs::ignore_verdict_takes_the_last_matching_pattern`
- Restricts folder patterns to directories. `ignore_verdict_tests.rs::ignore_verdict_takes_the_last_matching_pattern`
- Lets the last matching rule include or exclude. `ignore_verdict_tests.rs::ignore_verdict_takes_the_last_matching_pattern`
- Matches case exactly. `ignore_verdict_tests.rs::ignore_verdict_takes_the_last_matching_pattern`
- Matches non-UTF-8 names as bytes. `ignore_verdict_tests.rs::ignore_verdict_takes_the_last_matching_pattern`

## index_env_pairs
- Points Git at the supplied index. `index_env_pairs_tests.rs::unit_a_index_env_pairs_name_the_index_and_turn_split_index_off`
- Disables split indexes through one config pair. `index_env_pairs_tests.rs::unit_a_index_env_pairs_name_the_index_and_turn_split_index_off`

## index_has_skip_worktree
- Recognizes unmarked version 2 indexes. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`
- Rejects extended entries in version 2. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`
- Finds marks in later version 3 and compressed version 4 entries. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`
- Supports both object ID widths. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`
- Skips unrelated extensions. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`
- Returns unknown for an unmarked split index. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`
- Keeps a mark found before a split extension. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`
- Returns unknown for unsupported versions, bad signatures or truncation. `index_has_skip_worktree_tests.rs::index_has_skip_worktree_reads_marks_versions_and_extensions`

## index_info_stdin
- Writes the mode and ID for each supported entry kind. `index_info_stdin_tests.rs::index_info_stdin_writes_set_and_remove_lines`
- Uses mode zero and a zero ID of the requested width for removal. `index_info_stdin_tests.rs::index_info_stdin_writes_set_and_remove_lines`
- Preserves literal paths in ordered NUL-terminated records. `index_info_stdin_tests.rs::index_info_stdin_writes_set_and_remove_lines`

## info_exclude_file
- Uses .git/info/exclude for a directory. `info_exclude_file_tests.rs::folder_uses_dot_git_info_exclude`
- Joins a relative target without normalizing it. `info_exclude_file_tests.rs::relative_pointer_is_joined_without_normalization`
- Uses an absolute target instead of the working directory. `info_exclude_file_tests.rs::absolute_pointer_replaces_working_copy_directory`
- Finds and trims a pointer on a later line. `info_exclude_file_tests.rs::later_gitdir_line_is_found_and_target_is_trimmed`
- Uses the first matching pointer. `info_exclude_file_tests.rs::first_matching_line_wins`
- Takes a second pointer line as the target after a blank prefix. `info_exclude_file_tests.rs::blank_first_target_takes_the_next_gitdir_line`
- Accepts a target starting on the next line. `info_exclude_file_tests.rs::pointer_target_can_start_on_the_next_line`
- Returns nothing without a pointer. `info_exclude_file_tests.rs::missing_gitdir_line_is_none`
- Rejects an indented pointer. `info_exclude_file_tests.rs::leading_space_prevents_a_gitdir_line_match`
- Returns nothing for an absent entry. `info_exclude_file_tests.rs::absent_entry_has_no_exclude_file`

## is_allowed_label
- Requires an uppercase ASCII letter first. `is_allowed_label_tests.rs::is_allowed_label_keeps_spec_73`
- Allows only uppercase letters, digits and underscores thereafter. `is_allowed_label_tests.rs::is_allowed_label_keeps_spec_73`
- Limits names to 64 characters. `is_allowed_label_tests.rs::is_allowed_label_keeps_spec_73`
- Rejects Git, library and loader prefixes. `is_allowed_label_tests.rs::is_allowed_label_keeps_spec_73`
- Rejects reserved shell and environment names. `is_allowed_label_tests.rs::is_allowed_label_keeps_spec_73`
- Allows empty values. `is_allowed_label_tests.rs::is_allowed_label_keeps_spec_73`
- Rejects NUL or line breaks in values. `is_allowed_label_tests.rs::is_allowed_label_keeps_spec_73`

## is_at_expected
- Matches MustNotExist only against absence. `is_at_expected_tests.rs::is_at_expected_compares_the_read_back_ref`
- Compares expected and actual IDs case-insensitively. `is_at_expected_tests.rs::is_at_expected_compares_the_read_back_ref`
- Rejects missing or different IDs for an expected revision. `is_at_expected_tests.rs::is_at_expected_compares_the_read_back_ref`

## is_config_key
- Rejects a leading dash. `is_config_key_tests.rs::identifies_config_keys_safe_to_pass_to_git`
- Rejects NUL or line breaks. `is_config_key_tests.rs::identifies_config_keys_safe_to_pass_to_git`
- Leaves other syntax including empty keys to Git. `is_config_key_tests.rs::identifies_config_keys_safe_to_pass_to_git`

## is_full_revision_id
- Requires exactly 40 or 64 digits. `is_full_revision_id_tests.rs::is_full_revision_id_accepts_only_forty_or_sixty_four_ascii_hex_digits`
- Accepts only ASCII hexadecimal characters. `is_full_revision_id_tests.rs::is_full_revision_id_accepts_only_forty_or_sixty_four_ascii_hex_digits`

## is_option_like
- Treats only names starting with a dash as options. `is_option_like_tests.rs::unit_a_only_names_starting_with_dash_are_option_like`

## is_private_slot_file
- Requires a regular file. `is_private_slot_file_tests.rs::only_our_own_owner_only_regular_file_with_one_link_is_private`
- Requires the current owner. `is_private_slot_file_tests.rs::only_our_own_owner_only_regular_file_with_one_link_is_private`
- Rejects group or other permissions. `is_private_slot_file_tests.rs::only_our_own_owner_only_regular_file_with_one_link_is_private`
- Requires exactly one link. `is_private_slot_file_tests.rs::only_our_own_owner_only_regular_file_with_one_link_is_private`

## is_revision_id
- Accepts ASCII hexadecimal IDs of length 4 through 64. `is_revision_id_tests.rs::unit_a_accepts_only_four_through_sixty_four_ascii_hex_digits`
- Rejects nonhexadecimal characters even at valid lengths. `is_revision_id_tests.rs::unit_a_rejects_non_hex_even_at_valid_lengths`

## is_usable_remote
- Accepts internal dashes. `is_usable_remote_tests.rs::is_usable_remote_refuses_empty_dash_led_and_nul_names`
- Rejects empty or dash-led names. `is_usable_remote_tests.rs::is_usable_remote_refuses_empty_dash_led_and_nul_names`
- Rejects embedded NUL. `is_usable_remote_tests.rs::is_usable_remote_refuses_empty_dash_led_and_nul_names`

## kept_length
- Trims unescaped trailing spaces. `kept_length_tests.rs::kept_length_trims_only_unescaped_trailing_spaces`
- Keeps an escaped trailing space with its backslash. `kept_length_tests.rs::kept_length_trims_only_unescaped_trailing_spaces`
- Leaves a line without trailing spaces unchanged. `kept_length_tests.rs::kept_length_trims_only_unescaped_trailing_spaces`
- Returns 0 for an all-spaces line. `kept_length_tests.rs::kept_length_trims_only_unescaped_trailing_spaces`
- Returns 0 for an empty line. `kept_length_tests.rs::kept_length_trims_only_unescaped_trailing_spaces`
- An escaped backslash does not escape the following space. `kept_length_tests.rs::kept_length_trims_only_unescaped_trailing_spaces`
- Keeps a lone trailing backslash. `kept_length_tests.rs::kept_length_trims_only_unescaped_trailing_spaces`

## kind_of_mode
- Maps 100644 and 100755 to regular and executable files. `kind_of_mode_tests.rs::kind_of_mode_names_the_four_modes_and_nothing_else`
- Maps 120000 to links and 160000 to nested repositories. `kind_of_mode_tests.rs::kind_of_mode_names_the_four_modes_and_nothing_else`
- Returns no kind for folders or unknown modes. `kind_of_mode_tests.rs::kind_of_mode_names_the_four_modes_and_nothing_else`

## label_env
- Returns no pair without a label. `label_env_tests.rs::label_env_sets_an_allowed_label_and_refuses_the_rest`
- Passes an allowed name and value unchanged. `label_env_tests.rs::label_env_sets_an_allowed_label_and_refuses_the_rest`
- Rejects a disallowed label. `label_env_tests.rs::label_env_sets_an_allowed_label_and_refuses_the_rest`

## layer_above_candidates
- Orders parent, local upstream and trunk for an exact dotted branch name. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes the current branch as a trunk fallback. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Returns only the trunk for detached HEAD. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Returns no candidates without settings. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes upstreams with a nonlocal remote. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes merges outside refs/heads/. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes upstreams missing either key. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Skips empty names. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Keeps only the first occurrence of a candidate. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Uses the last setting for each branch key. `layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`

## levels_exclude
- Uses the deepest matching verdict. `levels_exclude_tests.rs::levels_exclude_applies_the_deepest_verdict`
- Falls back to shallower matches. `levels_exclude_tests.rs::levels_exclude_applies_the_deepest_verdict`
- Leaves unmatched paths included. `levels_exclude_tests.rs::levels_exclude_applies_the_deepest_verdict`
- Respects folder-only patterns. `levels_exclude_tests.rs::levels_exclude_applies_the_deepest_verdict`
- Resolves anchors relative to each level. `levels_exclude_tests.rs::levels_exclude_applies_the_deepest_verdict`

## lineage_config_records
- Returns no records for empty input. `lineage_config_records_tests.rs::lineage_records_keep_valid_pairs`
- Splits at the first newline, preserving order and empty values. `lineage_config_records_tests.rs::lineage_records_keep_valid_pairs`
- Skips non-UTF-8 records. `lineage_config_records_tests.rs::lineage_records_keep_valid_pairs`
- Skips keys without a newline. `lineage_config_records_tests.rs::lineage_records_keep_valid_pairs`

## lineage_trunk
- Returns no trunk if unset. `lineage_trunk_tests.rs::lineage_trunk_uses_last_value`
- Uses the final trunk setting. `lineage_trunk_tests.rs::lineage_trunk_uses_last_value`
- Returns no trunk for an empty last setting. `lineage_trunk_tests.rs::lineage_trunk_uses_last_value`

## listed_blob_ids
- Lists distinct blob IDs in first-seen order. `listed_blob_ids_tests.rs::listed_blob_ids_reads_the_blob_ids`
- Skips gitlinks. `listed_blob_ids_tests.rs::listed_blob_ids_reads_the_blob_ids`
- Returns no IDs for empty output. `listed_blob_ids_tests.rs::listed_blob_ids_reads_the_blob_ids`
- Rejects malformed records. `listed_blob_ids_tests.rs::listed_blob_ids_reads_the_blob_ids`

## listed_entries
- Splits on NUL bytes and drops empty entries, `.` and `./`. `listed_entries_tests.rs::listing_drops_empty_and_whole_working_directory_entries`
- Preserves order and repetitions. `listed_entries_tests.rs::listing_preserves_order_and_entry_spelling`
- Keeps trailing `/`, `./x` and entries that resemble but do not exactly match whole-directory markers. `listed_entries_tests.rs::listing_preserves_order_and_entry_spelling`
- On Unix, keeps non-UTF-8 bytes in file and folder names. `listed_entries_tests.rs::listing_preserves_order_and_entry_spelling`

## ls_tree_record
- Separates mode, type, ID and space-padded size from the path at the first tab. `ls_tree_record_tests.rs::ls_tree_record_splits_or_names_the_record`
- Keeps spaces and tabs in paths. `ls_tree_record_tests.rs::ls_tree_record_splits_or_names_the_record`
- Names records with missing or extra fields, including an empty ID or missing size. `ls_tree_record_tests.rs::ls_tree_record_splits_or_names_the_record`
- Rejects empty paths. `ls_tree_record_tests.rs::ls_tree_record_splits_or_names_the_record`
- Rejects non-UTF-8 headers and keeps path bytes unchanged. `ls_tree_record_tests.rs::ls_tree_record_splits_or_names_the_record`

## ls_tree_record_bytes
- Splits the three header fields at spaces. `ls_tree_record_bytes_tests.rs::ls_tree_record_bytes_splits_the_record`
- Preserves raw path bytes after the first tab. `ls_tree_record_bytes_tests.rs::ls_tree_record_bytes_splits_the_record`
- Names malformed or non-UTF-8 headers. `ls_tree_record_bytes_tests.rs::ls_tree_record_bytes_names_a_bad_record`
- Rejects missing tabs and empty paths. `ls_tree_record_bytes_tests.rs::ls_tree_record_bytes_names_a_bad_record`

## masked_args
- Replaces URL credentials with three stars. `masked_args_tests.rs::masked_args_masks_each_url_up_to_its_last_at`
- Preserves other arguments in order. `masked_args_tests.rs::masked_args_masks_each_url_up_to_its_last_at`

## mode_of
- Maps regular and executable files to 100644 and 100755. `mode_of_tests.rs::mode_of_gives_each_kind_its_git_mode_and_folder_none`
- Maps links and nested repositories to 120000 and 160000. `mode_of_tests.rs::mode_of_gives_each_kind_its_git_mode_and_folder_none`
- Returns no mode for a folder. `mode_of_tests.rs::mode_of_gives_each_kind_its_git_mode_and_folder_none`

## normalize_by_name
- Removes dot components. `normalize_by_name_tests.rs::normalize_by_name_removes_dot_and_dot_dot_parts_by_name`
- Cancels a name against a following parent component. `normalize_by_name_tests.rs::normalize_by_name_removes_dot_and_dot_dot_parts_by_name`
- Stops at an absolute root. `normalize_by_name_tests.rs::normalize_by_name_removes_dot_and_dot_dot_parts_by_name`
- Retains unresolved leading parents on relative paths. `normalize_by_name_tests.rs::normalize_by_name_removes_dot_and_dot_dot_parts_by_name`

## not_a_folder
- Recognizes files and missing paths as nonfolders. `not_a_folder_tests.rs::only_a_missing_path_or_one_that_is_not_a_folder_is_not_a_folder`
- Recognizes a path through a file as a nonfolder. `not_a_folder_tests.rs::only_a_missing_path_or_one_that_is_not_a_folder_is_not_a_folder`
- Does not treat a permission error as evidence of a nonfolder. `not_a_folder_tests.rs::only_a_missing_path_or_one_that_is_not_a_folder_is_not_a_folder`
- Returns false for a directory. `not_a_folder_tests.rs::only_a_missing_path_or_one_that_is_not_a_folder_is_not_a_folder`

## parse_added_lines
- Reports half-open added ranges for each hunk. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Sorts files by path. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Keeps deletion-only hunks without added ranges. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Omits deleted files. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Includes newly created files. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Decodes quoted names and preserves spaces. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Ignores apparent headers within hunk bodies. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Handles missing-newline markers. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Skips binary and mode-only changes. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Returns no files for empty input. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`
- Rejects malformed headers, bad quoting and short bodies. `parse_added_lines_tests.rs::parse_added_lines_reads_each_diff`

## parse_changes_status
- Maps A and D prefixes to added and deleted. `parse_changes_status_tests.rs::unit_a_maps_status_prefixes_and_keeps_path_bytes_and_order`
- Maps M and T to changed. `parse_changes_status_tests.rs::unit_a_maps_status_prefixes_and_keeps_path_bytes_and_order`
- Preserves path spelling and order. `parse_changes_status_tests.rs::unit_a_maps_status_prefixes_and_keeps_path_bytes_and_order`
- Reads rename and copy sources before destinations. `parse_changes_status_tests.rs::unit_a_rename_and_copy_take_old_then_new_path`
- Keeps following records aligned. `parse_changes_status_tests.rs::unit_a_rename_and_copy_take_old_then_new_path`
- Drops empty fields. `parse_changes_status_tests.rs::unit_a_empty_fields_are_dropped`
- Stops at an incomplete record without losing preceding entries. `parse_changes_status_tests.rs::unit_a_missing_path_ends_the_list`

## parse_checked_out
- Expands branch names under refs/heads/. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`
- Reads the revision independently of later entries. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`
- Omits the branch for detached HEAD. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`
- Omits the revision for an unborn branch. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`
- Rejects null and unknown branch markers. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`
- Requires both branch headers. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`
- Rejects invalid IDs. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`
- Rejects empty or non-UTF-8 names. `parse_checked_out_tests.rs::parse_checked_out_reads_the_branch_and_commit_headers`

## parse_commit_details
- Reads the tree and ordered parents including a parentless root. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Reads author and committer names, emails and dates. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Accepts case differences in the requested ID. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Ignores continuation lines as headers. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Returns an empty message for headers alone. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Preserves stored UTF-8 messages including NUL and trailing newlines. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Uses the converted log body for other encodings. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Rejects missing or noncommit objects before consulting the log. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Rejects mismatched IDs and truncated objects. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Requires tree, author and committer headers. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Rejects unterminated headers and short tree or parent IDs. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Requires six identity lines followed by a blank line. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Propagates log failures. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Rejects invalid UTF-8 in identities or decoded messages. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`
- Rejects NUL in a message requiring conversion. `parse_commit_details_tests.rs::parse_commit_details_reads_the_stored_commit_or_fails`

## parse_commit_signature
- Maps G and B to good and bad signatures. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Distinguishes unknown validity, expiry and revocation codes. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Keeps stderr for an unverifiable signature. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Consults signature presence only for N to distinguish unsigned from unverifiable. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Treats empty signer or key fields as absent. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Accepts a missing final newline. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Requires exactly three fields. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Rejects unknown verdict codes. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`
- Rejects invalid UTF-8 in signer or key. `parse_commit_signature_tests.rs::parse_commit_signature_reads_the_verdict_signer_and_key`

## parse_config_origin
- Recognizes system, global, local and worktree scopes. `parse_config_origin_tests.rs::parses_config_records`
- Preserves relative and absolute file paths. `parse_config_origin_tests.rs::parses_config_records`
- Preserves empty and multiline values. `parse_config_origin_tests.rs::parses_config_records`
- Requires exactly three NUL-terminated fields. `parse_config_origin_tests.rs::parses_config_records`
- Rejects non-file origins and unknown scopes. `parse_config_origin_tests.rs::parses_config_records`
- Rejects invalid UTF-8 in origins or values. `parse_config_origin_tests.rs::parses_config_records`

## parse_hunk_header
- Returns old count, new start and new count. `parse_hunk_header_tests.rs::parse_hunk_header_reads_each_line`
- Defaults omitted counts to one. `parse_hunk_header_tests.rs::parse_hunk_header_reads_each_line`
- Allows zero counts and trailing function context. `parse_hunk_header_tests.rs::parse_hunk_header_reads_each_line`
- Requires both signs and complete delimiters. `parse_hunk_header_tests.rs::parse_hunk_header_reads_each_line`
- Rejects malformed or overflowing numbers. `parse_hunk_header_tests.rs::parse_hunk_header_reads_each_line`

## parse_ignore_file
- Skips blank lines and comments. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Preserves escaped markers and leading spaces. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Recognizes leading negation. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Trims only unescaped trailing spaces. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Anchors patterns with a leading or internal slash. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Marks trailing slashes as folder-only. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Preserves recursive stars. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Handles carriage returns and an initial byte order mark. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`
- Preserves pattern order and raw bytes. `parse_ignore_file_tests.rs::parse_ignore_file_reads_lines_as_git_does`

## parse_index_entries
- Returns no entries for empty output. `parse_index_entries_tests.rs::parse_index_entries_reads_every_entry_and_stage`
- Maps all four supported modes with their IDs. `parse_index_entries_tests.rs::parse_index_entries_reads_every_entry_and_stage`
- Keeps unmerged stages separately in order. `parse_index_entries_tests.rs::parse_index_entries_reads_every_entry_and_stage`
- Preserves spaces and newlines in paths. `parse_index_entries_tests.rs::parse_index_entries_reads_every_entry_and_stage`
- Rejects unsupported modes. `parse_index_entries_tests.rs::parse_index_entries_reads_every_entry_and_stage`
- Rejects stages outside zero through three. `parse_index_entries_tests.rs::parse_index_entries_reads_every_entry_and_stage`
- Fails the whole listing for a short ID. `parse_index_entries_tests.rs::parse_index_entries_reads_every_entry_and_stage`

## parse_index_records
- Reads mode, object and stage in listing order. `parse_index_records_tests.rs::parse_index_records_reads_ls_files_stage_output`
- Accepts a final record without NUL. `parse_index_records_tests.rs::parse_index_records_reads_ls_files_stage_output`
- Preserves spaces and tabs after the first tab. `parse_index_records_tests.rs::parse_index_records_reads_ls_files_stage_output`
- Rejects missing tabs. `parse_index_records_tests.rs::parse_index_records_reads_ls_files_stage_output`
- Requires three nonempty header fields. `parse_index_records_tests.rs::parse_index_records_reads_ls_files_stage_output`
- Rejects empty paths. `parse_index_records_tests.rs::parse_index_records_reads_ls_files_stage_output`

## parse_layer_changes
- Returns no changes for empty output. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`
- Reads deletions without a blob and additions with the destination id in order. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`
- Reads modifications with the destination id, preserving path newlines. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`
- Treats type changes as modifications. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`
- Fails naming the record for a non-UTF-8 path or header. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`
- Fails naming the record for an unknown status. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`
- Fails naming malformed headers, modes or ids. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`
- Fails naming records with empty paths or missing terminators. `parse_layer_changes_tests.rs::lineage_changes_read_raw_records`

## parse_name_status
- Maps added, deleted and changed status pairs. `parse_name_status_tests.rs::unit_a_maps_status_pairs_and_preserves_paths_and_order`
- Preserves paths and order. `parse_name_status_tests.rs::unit_a_maps_status_pairs_and_preserves_paths_and_order`
- Stops at an empty status token. `parse_name_status_tests.rs::unit_a_empty_trailing_token_ends_the_list`

## parse_nested_pins
- Ignores non-gitlinks. `parse_nested_pins_tests.rs::parse_nested_pins_reads_gitlinks_from_staged_listing`
- Sorts pins by path. `parse_nested_pins_tests.rs::parse_nested_pins_reads_gitlinks_from_staged_listing`
- Keeps the lowest stage per path regardless of order. `parse_nested_pins_tests.rs::parse_nested_pins_reads_gitlinks_from_staged_listing`
- Rejects empty paths even on non-gitlinks. `parse_nested_pins_tests.rs::parse_nested_pins_reads_gitlinks_from_staged_listing`
- Rejects non-UTF-8 gitlink paths. `parse_nested_pins_tests.rs::parse_nested_pins_reads_gitlinks_from_staged_listing`

## parse_object_batch
- Reads exact byte lengths including embedded LF and NUL. `parse_object_batch_tests.rs::parse_object_batch_reads_objects_in_request_order`
- Preserves request order, empty objects and repeats. `parse_object_batch_tests.rs::parse_object_batch_reads_objects_in_request_order`
- Accepts an empty batch. `parse_object_batch_tests.rs::parse_object_batch_reads_objects_in_request_order`
- Rejects missing or ambiguous objects. `parse_object_batch_tests.rs::parse_object_batch_fails_on_missing_short_or_miscounted_records`
- Rejects malformed sizes and truncated records. `parse_object_batch_tests.rs::parse_object_batch_fails_on_missing_short_or_miscounted_records`
- Rejects counts that differ from the request. `parse_object_batch_tests.rs::parse_object_batch_fails_on_missing_short_or_miscounted_records`

## parse_partial_paths
- Returns cone directories in order. `parse_partial_paths_tests.rs::parse_partial_paths_reads_cone_folders_and_refuses_raw_patterns`
- Decodes C-quoted folder names. `parse_partial_paths_tests.rs::parse_partial_paths_reads_cone_folders_and_refuses_raw_patterns`
- Accepts an empty cone. `parse_partial_paths_tests.rs::parse_partial_paths_reads_cone_folders_and_refuses_raw_patterns`
- Rejects raw non-cone patterns. `parse_partial_paths_tests.rs::parse_partial_paths_reads_cone_folders_and_refuses_raw_patterns`
- Rejects invalid quoting. `parse_partial_paths_tests.rs::parse_partial_paths_reads_cone_folders_and_refuses_raw_patterns`

## parse_patch_id
- Returns no ID for blank input. `parse_patch_id_tests.rs::parse_patch_id_answers_the_first_field_when_it_is_a_full_id`
- Returns the first full SHA-1 or SHA-256 ID field. `parse_patch_id_tests.rs::parse_patch_id_answers_the_first_field_when_it_is_a_full_id`
- Fails when the first field is not a full hexadecimal ID. `parse_patch_id_tests.rs::parse_patch_id_refuses_a_first_field_that_is_not_a_full_id`

## parse_porcelain_status
- Makes ordinary and untracked names relative to the prefix. `parse_porcelain_status_tests.rs::unit_a_ordinary_and_untracked_paths_are_relative_to_prefix`
- Lists rename sources before destinations. `parse_porcelain_status_tests.rs::unit_a_rename_includes_from_before_to`
- Keeps only the relative destination when a rename starts outside the prefix. `status/parse_porcelain_status_tests.rs::unit_a_rename_includes_from_before_to`
- Reads the eleventh field of unmerged records. `parse_porcelain_status_tests.rs::unit_a_unmerged_path_is_the_eleventh_field`
- Keeps the first occurrence only. `parse_porcelain_status_tests.rs::unit_a_keeps_only_first_occurrence_and_drops_empty_and_outside_prefix`
- Drops empty paths and paths outside the prefix. `parse_porcelain_status_tests.rs::unit_a_keeps_only_first_occurrence_and_drops_empty_and_outside_prefix`
- Keeps root-relative names for an empty prefix. `parse_porcelain_status_tests.rs::unit_a_empty_prefix_keeps_root_relative_paths`

## parse_promisor_remote
- Prefers a nonempty partial clone setting. `parse_promisor_remote_tests.rs::parse_promisor_remote_names_the_promisor_remote`
- Recognizes bare or affirmative promisor settings without regard to boolean case. `parse_promisor_remote_tests.rs::parse_promisor_remote_names_the_promisor_remote`
- Preserves dots and case in remote names. `parse_promisor_remote_tests.rs::parse_promisor_remote_names_the_promisor_remote`
- Returns no remote for absent or false settings. `parse_promisor_remote_tests.rs::parse_promisor_remote_names_the_promisor_remote`

## parse_push_urls
- Keeps URLs in printed order. `parse_push_urls_tests.rs::parse_push_urls_keeps_each_line_exactly_or_refuses_the_output`
- Preserves carriage returns. `parse_push_urls_tests.rs::parse_push_urls_keeps_each_line_exactly_or_refuses_the_output`
- Returns an empty list for empty output. `parse_push_urls_tests.rs::parse_push_urls_keeps_each_line_exactly_or_refuses_the_output`
- Requires a final LF on nonempty output. `parse_push_urls_tests.rs::parse_push_urls_keeps_each_line_exactly_or_refuses_the_output`
- Rejects invalid UTF-8. `parse_push_urls_tests.rs::parse_push_urls_keeps_each_line_exactly_or_refuses_the_output`

## parse_ref_values
- Uses the requested space or tab separator. `parse_ref_values_tests.rs::parse_ref_values_reads_each_line_in_order_or_refuses_the_output`
- Keeps names and IDs in order including peeled refs. `parse_ref_values_tests.rs::parse_ref_values_reads_each_line_in_order_or_refuses_the_output`
- Returns an empty list for empty output. `parse_ref_values_tests.rs::parse_ref_values_reads_each_line_in_order_or_refuses_the_output`
- Requires a final newline on nonempty output. `parse_ref_values_tests.rs::parse_ref_values_reads_each_line_in_order_or_refuses_the_output`
- Rejects invalid UTF-8. `parse_ref_values_tests.rs::parse_ref_values_reads_each_line_in_order_or_refuses_the_output`
- Rejects invalid IDs or empty names. `parse_ref_values_tests.rs::parse_ref_values_reads_each_line_in_order_or_refuses_the_output`

## parse_revision_count
- Trims surrounding whitespace. `parse_revision_count_tests.rs::decimal_counts_are_trimmed_and_parsed`
- Parses decimal counts from zero through the largest u64. `parse_revision_count_tests.rs::decimal_counts_are_trimmed_and_parsed`
- Rejects blank input. `parse_revision_count_tests.rs::blank_count_is_failed`
- Rejects signs, non-ASCII digits and other nondecimal text. `parse_revision_count_tests.rs::non_ascii_digits_and_other_characters_are_failed`
- Rejects overflow. `parse_revision_count_tests.rs::count_above_u64_max_is_failed`

## parse_revision_lines
- Reads full SHA-1 or SHA-256 IDs in order. `parse_revision_lines_tests.rs::parse_revision_lines_reads_one_full_id_per_line_or_fails`
- Accepts an unterminated last line. `parse_revision_lines_tests.rs::parse_revision_lines_reads_one_full_id_per_line_or_fails`
- Returns an empty list for empty output. `parse_revision_lines_tests.rs::parse_revision_lines_reads_one_full_id_per_line_or_fails`
- Rejects blank lines. `parse_revision_lines_tests.rs::parse_revision_lines_reads_one_full_id_per_line_or_fails`
- Rejects abbreviated IDs, boundary markers and carriage returns. `parse_revision_lines_tests.rs::parse_revision_lines_reads_one_full_id_per_line_or_fails`

## parse_staged_entries
- Splits on NUL bytes and keeps each path after the first tab in entry order. `parse_staged_entries_tests.rs::unit_a_preserves_paths_and_entry_order`
- On Unix, distinct non-UTF-8 names keep their exact bytes. `parse_staged_entries_tests.rs::staged_entries_keep_non_utf8_bytes`
- Off Unix, one non-UTF-8 path fails the entire listing with `Failed("path is not valid UTF-8: caf\xe9")`. `parse_staged_entries_tests.rs::one_non_utf8_name_fails_the_staged_listing`
- Skips records without a tab. `parse_staged_entries_tests.rs::unit_a_skips_entries_without_tabs`
- Marks S but not H as skip-worktree. `parse_staged_entries_tests.rs::unit_a_marks_s_but_not_h_as_skip_worktree`
- Recognizes mode 160000 after the tag. `parse_staged_entries_tests.rs::unit_a_detects_gitlink_mode_after_tag`
- Sets both flags for a skipped gitlink. `parse_staged_entries_tests.rs::unit_a_marks_skip_worktree_gitlink_with_both_flags`
- Leaves skip-worktree clear for other tags. `parse_staged_entries_tests.rs::unit_a_other_tags_are_not_skip_worktree`

## parse_tracked_entries
- Reads supported modes and preserves path order. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Marks cached entries checked out. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Marks deleted entries missing. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Gives skip-worktree precedence over missing. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Combines unmerged stages using the first kind. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Accepts an unterminated last entry. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Preserves whitespace in paths. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Rejects unsupported modes and tags. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Rejects malformed headers or missing paths. `parse_tracked_entries_tests.rs::parse_tracked_entries_reads_ls_files_staged_tagged_output`
- Preserves non-UTF-8 path bytes on Unix. `parse_tracked_entries_tests.rs::parse_tracked_entries_keeps_a_non_utf8_path_on_unix`

## parse_trailers
- Splits each line at the first colon-space separator. `parse_trailers_tests.rs::parse_trailers_splits_each_line_at_its_first_separator_or_refuses_the_output`
- Keeps trailer order and empty values. `parse_trailers_tests.rs::parse_trailers_splits_each_line_at_its_first_separator_or_refuses_the_output`
- Returns an empty list without trailers. `parse_trailers_tests.rs::parse_trailers_splits_each_line_at_its_first_separator_or_refuses_the_output`
- Rejects lines without a separator. `parse_trailers_tests.rs::parse_trailers_splits_each_line_at_its_first_separator_or_refuses_the_output`
- Rejects invalid UTF-8. `parse_trailers_tests.rs::parse_trailers_splits_each_line_at_its_first_separator_or_refuses_the_output`

## parse_tree_entry
- Matches literal path bytes exactly. `parse_tree_entry_tests.rs::parse_tree_entry_answers_the_record_at_the_path`
- Returns no entry for an absent path. `parse_tree_entry_tests.rs::parse_tree_entry_answers_the_record_at_the_path`
- Recognizes files, executables, links, nested repositories and folders. `parse_tree_entry_tests.rs::parse_tree_entry_answers_the_record_at_the_path`
- Accepts both full ID lengths. `parse_tree_entry_tests.rs::parse_tree_entry_answers_the_record_at_the_path`
- Rejects short IDs. `parse_tree_entry_tests.rs::parse_tree_entry_fails_on_bad_records`
- Rejects unsupported modes. `parse_tree_entry_tests.rs::parse_tree_entry_fails_on_bad_records`

## parse_tree_listing
- Keeps non-UTF-8 path bytes and displays invalid sequences as U+FFFD. `parse_tree_listing_tests.rs::parse_tree_listing_reads_records_in_order`
- Returns files, executables and links with byte sizes and nested repositories with None in order. `parse_tree_listing_tests.rs::parse_tree_listing_reads_records_in_order`
- Reads zero and sizes beyond 32 bits. `parse_tree_listing_tests.rs::parse_tree_listing_reads_records_in_order`
- Preserves Unicode and spaces in paths. `parse_tree_listing_tests.rs::parse_tree_listing_reads_records_in_order`
- Accepts a last record without NUL. `parse_tree_listing_tests.rs::parse_tree_listing_reads_records_in_order`
- Returns no entries for empty output. `parse_tree_listing_tests.rs::parse_tree_listing_reads_records_in_order`
- Rejects a dash, non-digits or u64 overflow for file and link sizes. `parse_tree_listing_tests.rs::parse_tree_listing_fails_on_bad_records`
- Rejects folders and malformed or unsupported modes. `parse_tree_listing_tests.rs::parse_tree_listing_fails_on_bad_records`

## parse_untracked_entries
- Splits at NUL and drops empty fields. `parse_untracked_entries_tests.rs::parse_untracked_entries_splits_on_nul_keeping_order_repeats_and_bytes`
- Preserves path order and repeats. `parse_untracked_entries_tests.rs::parse_untracked_entries_splits_on_nul_keeping_order_repeats_and_bytes`
- Accepts a final path without NUL. `parse_untracked_entries_tests.rs::parse_untracked_entries_splits_on_nul_keeping_order_repeats_and_bytes`
- Keeps non-UTF-8 bytes on Unix; elsewhere the entire listing fails with `Failed("path is not valid UTF-8: odd\xff")`. `parse_untracked_entries_tests.rs::parse_untracked_entries_splits_on_nul_keeping_order_repeats_and_bytes`

## parse_working_copy_changes
- Groups changed, untracked and conflicted paths in Git order. `parse_working_copy_changes_tests.rs::parse_working_copy_changes_sorts_each_record_by_kind_in_gits_order`
- Returns empty groups for clean status. `parse_working_copy_changes_tests.rs::parse_working_copy_changes_sorts_each_record_by_kind_in_gits_order`
- Keeps line breaks in paths. `parse_working_copy_changes_tests.rs::parse_working_copy_changes_sorts_each_record_by_kind_in_gits_order`
- Rejects ignored, rename and header records. `parse_working_copy_changes_tests.rs::parse_working_copy_changes_sorts_each_record_by_kind_in_gits_order`
- Rejects malformed fields or missing paths. `parse_working_copy_changes_tests.rs::parse_working_copy_changes_sorts_each_record_by_kind_in_gits_order`
- Preserves non-UTF-8 path bytes on Unix. `parse_working_copy_changes_tests.rs::parse_working_copy_changes_keeps_a_non_utf8_path_as_its_bytes`

## parse_worktree_list
- Preserves printed worktree paths. `parse_worktree_list_tests.rs::unit_a_parses_heads_and_branches_and_preserves_printed_paths`
- Trims HEAD values and keeps full branch names. `parse_worktree_list_tests.rs::unit_a_parses_heads_and_branches_and_preserves_printed_paths`
- Leaves detached worktrees without a branch. `parse_worktree_list_tests.rs::unit_a_parses_heads_and_branches_and_preserves_printed_paths`
- Clears both fields for bare worktrees. `parse_worktree_list_tests.rs::unit_a_bare_and_missing_or_empty_heads_have_no_revision`
- Leaves missing or empty HEAD without a revision. `parse_worktree_list_tests.rs::unit_a_bare_and_missing_or_empty_heads_have_no_revision`
- Accepts CRLF. `parse_worktree_list_tests.rs::unit_a_accepts_crlf_and_ignores_lines_outside_a_block`
- Ignores lines outside worktree blocks. `parse_worktree_list_tests.rs::unit_a_accepts_crlf_and_ignores_lines_outside_a_block`

## tree_path_bytes
- q46's path check, shared by q46 and q99: refuses an empty path, a trailing `/`, a NUL, or any `.` or `..` segment with `Failed("not a usable tree path: ...")` before git runs. `tree_path_bytes_tests.rs::tree_path_bytes_keeps_literal_names_and_reports_unusable_paths`
- Accepts names that only contain dots (`..x`, `.hidden`, `a..b`) and keeps non-UTF-8 bytes on Unix. `tree_path_bytes_tests.rs::tree_path_bytes_keeps_literal_names_and_reports_unusable_paths`

## path_from_bytes
- Keeps non-UTF-8 bytes on Unix. `path_from_bytes_tests.rs::a_non_utf8_name_keeps_its_bytes_on_unix`
- Preserves UTF-8 names. `path_from_bytes_tests.rs::a_utf8_name_round_trips`
- Off Unix, names the complete invalid path in `Failed("path is not valid UTF-8: caf\xe9.ts")`. `path_from_bytes_tests.rs::a_non_utf8_name_is_failed_off_unix`

## paths_in_the_way
- Intersects changed paths with staged and working tree differences. `paths_in_the_way_tests.rs::paths_in_the_way_lists_changed_paths_that_differ_locally_and_the_named_one`
- Includes the named obstruction even without an intersection. `paths_in_the_way_tests.rs::paths_in_the_way_lists_changed_paths_that_differ_locally_and_the_named_one`
- Sorts and deduplicates results. `paths_in_the_way_tests.rs::paths_in_the_way_lists_changed_paths_that_differ_locally_and_the_named_one`
- Omits paths deleted from disk. `paths_in_the_way_tests.rs::paths_in_the_way_lists_changed_paths_that_differ_locally_and_the_named_one`

## paths_once
- Empty input stays empty. `paths_once_tests.rs::keeps_first_position`
- Distinct paths keep their order. `paths_once_tests.rs::keeps_first_position`
- Adjacent repeats collapse to one path. `paths_once_tests.rs::keeps_first_position`
- Separated repeats keep only the first position. `paths_once_tests.rs::keeps_first_position`

## person_env
- Sets name, email and date for a supplied identity. `person_env_tests.rs::person_env_sets_removes_or_refuses`
- Clears all three variables for an absent identity. `person_env_tests.rs::person_env_sets_removes_or_refuses`
- Leaves empty names and emails to Git. `person_env_tests.rs::person_env_sets_removes_or_refuses`
- Rejects angle brackets in names and emails. `person_env_tests.rs::person_env_sets_removes_or_refuses`
- Rejects NUL and line breaks in all fields. `person_env_tests.rs::person_env_sets_removes_or_refuses`

## push_record
- Returns the destination for recognized status records. `push_record_tests.rs::push_record_reads_porcelain_lines`
- Reports creations, updates and deletions as pushed. `push_record_tests.rs::push_record_reads_porcelain_lines`
- Distinguishes up-to-date refs. `push_record_tests.rs::push_record_reads_porcelain_lines`
- Recognizes stale leases. `push_record_tests.rs::push_record_reads_porcelain_lines`
- Maps fetch-first and non-fast-forward refusals together. `push_record_tests.rs::push_record_reads_porcelain_lines`
- Recognizes hook refusals. `push_record_tests.rs::push_record_reads_porcelain_lines`
- Retains other refusal reasons including atomic push failure. `push_record_tests.rs::push_record_reads_porcelain_lines`
- Skips nonrecords and unknown flags. `push_record_tests.rs::push_record_reads_porcelain_lines`

## push_refs_args
- Requests porcelain output without extra tags, recursion or signing. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Includes the atomic option when requested. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Builds leases before ordered refspecs. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Uses an empty source for deletion. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Rejects unusable remotes. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Rejects short names and refspec syntax. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Rejects duplicate destinations. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Rejects deletions without an expected ID. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`
- Rejects abbreviated local and expected IDs. `push_refs_args_tests.rs::push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order`

## push_tracking_refs
- Maps fetch patterns for a remote name or exact URL. `push_tracking_refs_tests.rs::push_tracking_refs_maps_through_the_fetch_refspecs`
- Preserves dotted remote names. `push_tracking_refs_tests.rs::push_tracking_refs_maps_through_the_fetch_refspecs`
- Ignores negative refspecs: a pushed ref maps through the first matching positive refspec even when a negative one matches it. `push_tracking_refs_tests.rs::push_tracking_refs_maps_through_the_fetch_refspecs`
- Uses the first matching explicit mapping. `push_tracking_refs_tests.rs::push_tracking_refs_maps_through_the_fetch_refspecs`
- Returns no tracking refs without matching config. `push_tracking_refs_tests.rs::push_tracking_refs_maps_through_the_fetch_refspecs`

## read_file_kind_settings
- Defaults file mode to true. `read_file_kind_settings_tests.rs::reads_last_record_per_key_with_git_defaults`
- Defaults symlinks to false on Windows and true elsewhere. `read_file_kind_settings_tests.rs::reads_last_record_per_key_with_git_defaults`
- Uses the last boolean for each key independently. `read_file_kind_settings_tests.rs::reads_last_record_per_key_with_git_defaults`
- Rejects unknown keys or nonboolean values. `read_file_kind_settings_tests.rs::reads_last_record_per_key_with_git_defaults`

## read_git_slot_token
- Starts fresh without an inherited token. `read_git_slot_token_tests.rs::read_git_slot_token_answers_each_inherited_value`
- Keeps the in-process token. `read_git_slot_token_tests.rs::read_git_slot_token_answers_each_inherited_value`
- Appends a nesting suffix to a slot in the designated directory. `read_git_slot_token_tests.rs::read_git_slot_token_answers_each_inherited_value`
- Falls back to in-process for outside, relative or escaping paths. `read_git_slot_token_tests.rs::read_git_slot_token_answers_each_inherited_value`
- Falls back to in-process without a usable directory for a slot. `read_git_slot_token_tests.rs::read_git_slot_token_answers_each_inherited_value`

## read_gpgsign
- Reads true or false from one NUL-terminated record. `read_gpgsign_tests.rs::reads_one_boolean_record`
- Rejects absent, unterminated or multiple records. `read_gpgsign_tests.rs::reads_one_boolean_record`
- Rejects other boolean spellings. `read_gpgsign_tests.rs::reads_one_boolean_record`

## read_head_target
- Reads only the first line. `read_head_target_tests.rs::read_head_target_reads_the_first_line`
- Accepts optional spaces or tabs after the ref prefix. `read_head_target_tests.rs::read_head_target_reads_the_first_line`
- Trims trailing whitespace. `read_head_target_tests.rs::read_head_target_reads_the_first_line`
- Recognizes full SHA-1 and SHA-256 IDs as detached. `read_head_target_tests.rs::read_head_target_reads_the_first_line`
- Requires symbolic names under refs/. `read_head_target_tests.rs::read_head_target_reads_the_first_line`
- Rejects empty, dot and parent components. `read_head_target_tests.rs::read_head_target_reads_the_first_line`
- Rejects short IDs, invalid UTF-8 and malformed targets. `read_head_target_tests.rs::read_head_target_reads_the_first_line`

## read_move_refusal
- Extracts paths from outdated or overwritten entry errors. `read_move_refusal_tests.rs::read_move_refusal_reads_the_path_git_names`
- Recognizes untracked overwrite and removal errors. `read_move_refusal_tests.rs::read_move_refusal_reads_the_path_git_names`
- Preserves embedded apostrophes. `read_move_refusal_tests.rs::read_move_refusal_reads_the_path_git_names`
- Skips preceding hints. `read_move_refusal_tests.rs::read_move_refusal_reads_the_path_git_names`
- Returns nothing for unrelated errors. `read_move_refusal_tests.rs::read_move_refusal_reads_the_path_git_names`

## read_remote_messages
- Keeps only remote lines in order including blank messages. `read_remote_messages_tests.rs::read_remote_messages_keeps_and_cleans_remote_lines`
- Handles CR, LF and CRLF. `read_remote_messages_tests.rs::read_remote_messages_keeps_and_cleans_remote_lines`
- Preserves indentation. `read_remote_messages_tests.rs::read_remote_messages_keeps_and_cleans_remote_lines`
- Removes terminal clear sequences and padding. `read_remote_messages_tests.rs::read_remote_messages_keeps_and_cleans_remote_lines`
- Replaces invalid UTF-8 lossily. `read_remote_messages_tests.rs::read_remote_messages_keeps_and_cleans_remote_lines`
- Masks URL credentials. `read_remote_messages_tests.rs::read_remote_messages_keeps_and_cleans_remote_lines`

## read_sparse_patterns
- Skips a leading UTF-8 BOM. `read_sparse_patterns_tests.rs::reads_full_patterns`
- Empty or BOM-only input yields no patterns. `read_sparse_patterns_tests.rs::reads_full_patterns`
- Rejects invalid UTF-8 even in comments, naming the file. `read_sparse_patterns_tests.rs::reads_full_patterns`
- Drops raw blank lines and comments before removing CR and spaces. `read_sparse_patterns_tests.rs::reads_full_patterns`
- Keeps patterns in order, including repeats and an unterminated last line. `read_sparse_patterns_tests.rs::reads_full_patterns`
- Preserves escapes, tabs and lone backslashes while dropping unescaped trailing spaces. `read_sparse_patterns_tests.rs::reads_full_patterns`

## read_system_version
- Keeps vendor and prerelease suffixes. `read_system_version_tests.rs::read_system_version_reads_found_and_the_write_floor`
- Compares versions numerically against the 2.46 write floor. `read_system_version_tests.rs::read_system_version_reads_found_and_the_write_floor`
- Rejects missing prefixes and incomplete versions. `read_system_version_tests.rs::read_system_version_reads_found_and_the_write_floor`
- Rejects overflowing version components. `read_system_version_tests.rs::read_system_version_reads_found_and_the_write_floor`

## read_unmerged_paths
- Lists each unmerged path once in first-seen order. `read_unmerged_paths_tests.rs::read_unmerged_paths_names_each_path_once_in_order`
- Returns no paths for empty output. `read_unmerged_paths_tests.rs::read_unmerged_paths_names_each_path_once_in_order`
- Rejects missing tabs and non-UTF-8 paths. `read_unmerged_paths_tests.rs::read_unmerged_paths_names_each_path_once_in_order`

## ref_lock_paths
- Places index and HEAD locks in the worktree store. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`
- Keeps bisect, worktree and rewritten refs local. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`
- Places ordinary ref locks in the shared store. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`
- Lists each ref once in request order. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`
- Adds one packed-refs lock for multiple refs. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`
- Adds a requested shallow lock after ref locks. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`
- Places shared config before worktree config. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`
- Returns no locks when none are requested. `ref_lock_paths_tests.rs::ref_lock_paths_names_each_lock_once_in_order`

## refspec_side_check
- Allows ordinary nested ref names. `refspec_side_check_tests.rs::refspec_side_check_refuses_refspec_syntax`
- Rejects colon, star and caret syntax. `refspec_side_check_tests.rs::refspec_side_check_refuses_refspec_syntax`

## reftable_refs
- Defaults to file storage when unspecified. `reftable_refs_tests.rs::reftable_refs_reads_extensions_ref_storage`
- Reads the last refStorage key case-insensitively. `reftable_refs_tests.rs::reftable_refs_reads_extensions_ref_storage`
- Distinguishes reftable from files. `reftable_refs_tests.rs::reftable_refs_reads_extensions_ref_storage`
- Names unsupported storage values. `reftable_refs_tests.rs::reftable_refs_reads_extensions_ref_storage`
- Names the config path for invalid UTF-8. `reftable_refs_tests.rs::reftable_refs_reads_extensions_ref_storage`

## refuse_tree_entries
- Rejects empty, absolute or NUL-containing paths. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Rejects empty, dot or parent components. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Rejects ancestor collisions in either order. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Rejects duplicate paths. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Rejects folder entries. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Requires full hexadecimal IDs. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Accepts both ID widths and four stored entry kinds. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Allows dash-led names and siblings. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`
- Allows an empty list. `refuse_tree_entries_tests.rs::refuse_tree_entries_refuses_unusable_entries_before_anything_runs`

## refuse_tree_paths
- Reports the first refusal in path order. `refuse_tree_paths_tests.rs::refuse_tree_paths_answers_first_refusal_in_path_order`
- Rejects empty paths and NUL. `refuse_tree_paths_tests.rs::refuse_tree_paths_answers_first_refusal_in_path_order`
- Distinguishes unstorable absolute, empty-component and dot-component paths. `refuse_tree_paths_tests.rs::refuse_tree_paths_answers_first_refusal_in_path_order`
- Allows leading dashes. `refuse_tree_paths_tests.rs::refuse_tree_paths_answers_first_refusal_in_path_order`

## repository_hash_length
- Defaults to 20 bytes for absent or SHA-1 settings. `repository_hash_length_tests.rs::repository_hash_length_reads_extensions_object_format`
- Returns 32 bytes for SHA-256. `repository_hash_length_tests.rs::repository_hash_length_reads_extensions_object_format`
- Uses the last case-insensitive extensions setting. `repository_hash_length_tests.rs::repository_hash_length_reads_extensions_object_format`
- Handles quotes and comments. `repository_hash_length_tests.rs::repository_hash_length_reads_extensions_object_format`
- Ignores unrelated sections and subsections. `repository_hash_length_tests.rs::repository_hash_length_reads_extensions_object_format`
- Returns no length for unknown formats or invalid UTF-8. `repository_hash_length_tests.rs::repository_hash_length_reads_extensions_object_format`

## rule_files_in_order
- Puts the exclude file before configured files. `rule_files_in_order_tests.rs::exclude_precedes_all_configured_files`
- Keeps configured order without an exclude file. `rule_files_in_order_tests.rs::configured_files_remain_in_order_without_exclude`
- Returns an empty list without files. `rule_files_in_order_tests.rs::no_files_produces_an_empty_list`
- Returns the exclude file alone without configured files. `rule_files_in_order_tests.rs::exclude_alone_is_returned_when_configured_files_are_empty`
- Keeps the exclude file when config fails. `rule_files_in_order_tests.rs::exclude_is_kept_when_config_fails`
- Preserves the config error without an exclude file. `rule_files_in_order_tests.rs::config_error_is_preserved_without_exclude`

## run_failure
- Adds masked arguments to a failure. `run_failure_tests.rs::run_failure_gives_a_failed_its_masked_args_and_signal_and_keeps_other_errors`
- Records the terminating Unix signal. `run_failure_tests.rs::run_failure_gives_a_failed_its_masked_args_and_signal_and_keeps_other_errors`
- Leaves other errors unchanged. `run_failure_tests.rs::run_failure_gives_a_failed_its_masked_args_and_signal_and_keeps_other_errors`

## sparse_query_path
- Removes one trailing slash and marks a folder. `sparse_query_path_tests.rs::sparse_query_path_drops_one_trailing_slash_and_refuses_unusable_paths`
- Leaves ordinary paths unmarked. `sparse_query_path_tests.rs::sparse_query_path_drops_one_trailing_slash_and_refuses_unusable_paths`
- Rejects unusable paths using the original spelling. `sparse_query_path_tests.rs::sparse_query_path_drops_one_trailing_slash_and_refuses_unusable_paths`

## star_run
- Returns the position after the star run. `star_run_tests.rs::star_run_ends_the_run_and_says_whether_it_crosses_folders`
- Lets multiple stars cross folders at component boundaries. `star_run_tests.rs::star_run_ends_the_run_and_says_whether_it_crosses_folders`
- Recognizes an escaped slash as a boundary. `star_run_tests.rs::star_run_ends_the_run_and_says_whether_it_crosses_folders`
- Keeps single or embedded stars within a component. `star_run_tests.rs::star_run_ends_the_run_and_says_whether_it_crosses_folders`

## status_paths
- Removes the status prefix from each entry. `status_paths_tests.rs::each_entry_gives_its_path_after_the_status_letters`
- Preserves non-UTF-8 bytes. `status_paths_tests.rs::a_name_that_is_not_utf8_comes_back_as_its_raw_bytes`
- Keeps repeated paths. `status_paths_tests.rs::a_repeated_path_is_kept_twice`
- Accepts a final entry without NUL. `status_paths_tests.rs::a_last_entry_without_a_nul_still_counts`
- Skips entries of at most three bytes. `status_paths_tests.rs::entries_of_three_bytes_or_fewer_give_nothing`
- Returns no paths for empty status. `status_paths_tests.rs::empty_status_gives_no_paths`
- Preserves spaces, line feeds and quotes. `status_paths_tests.rs::spaces_line_feeds_and_quotes_in_a_name_are_kept`

## stdin_path_line
- Wraps a plain path in quotes followed by LF. `stdin_path_line_tests.rs::zut_stdin_path_line_frames_plain_path`
- Escapes quotes and backslashes. `stdin_path_line_tests.rs::zut_stdin_path_line_escapes_quote_and_backslash`
- Encodes line feeds in octal. `stdin_path_line_tests.rs::zut_stdin_path_line_escapes_line_feed`
- Encodes carriage returns in octal. `stdin_path_line_tests.rs::zut_stdin_path_line_escapes_carriage_return`
- Encodes tabs in octal. `stdin_path_line_tests.rs::zut_stdin_path_line_escapes_tab`
- Pads low control bytes to three octal digits. `stdin_path_line_tests.rs::zut_stdin_path_line_escapes_low_control_byte`
- Escapes the delete byte in octal. `stdin_path_line_tests.rs::zut_stdin_path_line_escapes_delete_byte`
- Preserves UTF-8 bytes. `stdin_path_line_tests.rs::zut_stdin_path_line_preserves_utf8_bytes`
- Frames even an empty path. `stdin_path_line_tests.rs::zut_stdin_path_line_frames_empty_path`

## top_level_line
- Preserves trailing spaces. `top_level_line_tests.rs::a_top_level_ending_in_a_space_keeps_the_space`
- Preserves leading spaces. `top_level_line_tests.rs::a_leading_space_is_kept`
- Drops only one trailing LF. `top_level_line_tests.rs::only_one_trailing_line_feed_is_dropped`
- Keeps an unterminated plain line unchanged. `top_level_line_tests.rs::a_line_without_a_line_feed_is_unchanged`
- Returns empty text for empty input. `top_level_line_tests.rs::an_empty_answer_is_empty`
- Preserves CR before LF on Unix. `top_level_line_tests.rs::on_unix_a_carriage_return_before_the_line_feed_is_part_of_the_name`
- Drops CR before LF on Windows. `top_level_line_tests.rs::on_windows_a_carriage_return_before_the_line_feed_is_line_end`
- Preserves a final lone CR on Unix. `top_level_line_tests.rs::on_unix_a_carriage_return_without_a_line_feed_is_kept`
- Drops a final lone CR on Windows. `top_level_line_tests.rs::zut_on_windows_a_carriage_return_without_a_line_feed_is_line_end`
- Replaces invalid UTF-8 with the replacement character. `top_level_line_tests.rs::a_byte_that_is_not_utf8_becomes_the_replacement_character`

## try_take_place
- Increments the count once below capacity. `try_take_place_tests.rs::try_take_place_takes_only_below_capacity`
- Refuses a full slot pool without changing the count. `try_take_place_tests.rs::try_take_place_takes_only_below_capacity`

## unquote_c_path
- Decodes octal bytes. `unquote_c_path_tests.rs::unquote_c_path_reads_each_text`
- Unescapes quotes and backslashes. `unquote_c_path_tests.rs::unquote_c_path_reads_each_text`
- Decodes named control escapes. `unquote_c_path_tests.rs::unquote_c_path_reads_each_text`
- Preserves ordinary spaces. `unquote_c_path_tests.rs::unquote_c_path_reads_each_text`
- Rejects malformed quoted paths. `unquote_c_path_tests.rs::unquote_c_path_reads_each_text`

## update_refs_input
- Writes ordered NUL-delimited create, update and delete commands. `update_refs_input_tests.rs::update_refs_input_writes_the_z_commands_and_refuses_before_git`
- Writes nothing for an empty request. `update_refs_input_tests.rs::update_refs_input_writes_the_z_commands_and_refuses_before_git`
- Requires full ref names. `update_refs_input_tests.rs::update_refs_input_writes_the_z_commands_and_refuses_before_git`
- Requires full new and expected IDs. `update_refs_input_tests.rs::update_refs_input_writes_the_z_commands_and_refuses_before_git`
- Rejects duplicate refs. `update_refs_input_tests.rs::update_refs_input_writes_the_z_commands_and_refuses_before_git`
- Rejects deleting a ref required not to exist. `update_refs_input_tests.rs::update_refs_input_writes_the_z_commands_and_refuses_before_git`

## user_home
- Prefers HOME even when empty. `user_home_tests.rs::user_home_takes_home_then_userprofile_on_windows`
- Uses USERPROFILE only on Windows when HOME is absent. `user_home_tests.rs::user_home_takes_home_then_userprofile_on_windows`
- Returns nothing when neither variable exists. `user_home_tests.rs::user_home_takes_home_then_userprofile_on_windows`

## utf8_character_count
- Counts one leading byte per UTF-8 character. `utf8_character_count_tests.rs::utf8_character_count_counts_the_bytes_that_start_a_character`
- Returns zero for empty input. `utf8_character_count_tests.rs::utf8_character_count_counts_the_bytes_that_start_a_character`
- Adds correctly across chunks split inside multibyte characters. `utf8_character_count_tests.rs::utf8_character_count_over_chunks_split_inside_a_character_adds_up_to_the_whole`

## with_lock_suffix
- Appends .lock to relative and absolute file names. `with_lock_suffix_tests.rs::unit_a_with_lock_suffix_adds_lock_to_the_file_name`
- Preserves existing dotted suffixes. `with_lock_suffix_tests.rs::unit_a_with_lock_suffix_adds_lock_to_the_file_name`
