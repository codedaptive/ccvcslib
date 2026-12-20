## RealGitRun::reply
- deadline: A zero deadline returns DeadlinePassed with no locks. `git_run_tests.rs::real_git_run_meets_contract`
- cancel: A pre-cancelled handle returns Cancelled with no locks. `git_run_tests.rs::real_git_run_meets_contract`
- stall limit: A bounded stall returns Unavailable. `git_run_tests.rs::real_git_run_meets_contract`

## RealGitRun::output
- stdin and stdout bytes: A successful echo preserves NUL, invalid UTF-8 and the final newline with empty stderr. `git_run_tests.rs::real_git_run_meets_contract`
- fatal exit and stderr bytes: Exit 128 retains the fatal diagnostic and empty stdout. `git_run_tests.rs::real_git_run_meets_contract`
- environment set: Git reads the requested configuration value. `git_run_tests.rs::real_git_run_meets_contract`
- environment removed: Removing GIT_CONFIG_COUNT after setting it gives exit 1 with empty streams. `git_run_tests.rs::real_git_run_meets_contract`
- start failure: An oversized argument produces Failed with the git startup diagnostic. `git_run_tests.rs::real_git_run_meets_contract`
- start failure: The failure retains the argument. `git_run_tests.rs::real_git_run_meets_contract`
- start failure: The failure has neither exit status nor signal. `git_run_tests.rs::real_git_run_meets_contract`
- start failure: Unix reports OS error 7. `git_run_tests.rs::real_git_run_meets_contract`

## RealGitFiles::read_bytes
- file bytes: Returns NUL, invalid UTF-8 and the final newline unchanged. `git_files_tests.rs::real_git_files_meets_contract`
- missing read: Returns NotFound for an absent file. `git_files_tests.rs::real_git_files_meets_contract`
- refused read: Returns PermissionDenied on Unix when the fixture can deny access. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::read_dir
- folder entries: Returns both child paths regardless of enumeration order. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::kind
- file: Identifies a regular file without following links. `git_files_tests.rs::real_git_files_meets_contract`
- folder: Identifies a directory with following enabled. `git_files_tests.rs::real_git_files_meets_contract`
- missing: Returns NotFound for an absent path. `git_files_tests.rs::real_git_files_meets_contract`
- link: Identifies a Unix symlink without following it. `git_files_tests.rs::real_git_files_meets_contract`
- link target: Identifies the file behind a followed Unix symlink. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::exists
- missing exists: Returns false for an absent path. `git_files_tests.rs::real_git_files_meets_contract`
- file exists: Returns true for a regular file. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::home
- home: Some returns the supplied home path. `git_files_tests.rs::real_git_files_meets_contract`
- home: None returns no path. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::write
- Preserves binary bytes and the final newline. `git_files_tests.rs::real_git_files_meets_contract`
- A missing parent returns NotFound. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::copy
- Copies all four bytes and returns four. `git_files_tests.rs::real_git_files_meets_contract`
- A missing source returns NotFound. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::rename
- Moves the bytes and removes the source. `git_files_tests.rs::real_git_files_meets_contract`
- A missing source returns NotFound. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::create_new
- Creates an empty file. `git_files_tests.rs::real_git_files_meets_contract`
- A second creation returns AlreadyExists. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::remove_file
- Removes the file. `git_files_tests.rs::real_git_files_meets_contract`
- A second removal returns NotFound. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::create_dir
- Creates a path of folder kind. `git_files_tests.rs::real_git_files_meets_contract`
- A second creation returns AlreadyExists. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::remove_dir_all
- Removes the folder and its child. `git_files_tests.rs::real_git_files_meets_contract`
- A second removal returns NotFound. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::temp_dir
- Returns the system temporary directory. `git_files_tests.rs::real_git_files_meets_contract`

## RealGitFiles::absolute
- Resolves a relative path against the working directory. `git_files_tests.rs::real_git_files_meets_contract`
- An empty path returns InvalidInput. `git_files_tests.rs::real_git_files_meets_contract`

## CallScope::enter
- An inner control temporarily replaces the outer deadline. `call_scope_tests.rs::unit_call_scope_drop_restores_the_outer_call`
- Starts with no locks. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`
- Starts without a failed wait. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`

## CallScope::armed
- Returns false outside a scope and with default control. `call_scope_tests.rs::unit_call_scope_check_answers_each_control`
- Returns true for a deadline or a cancellation handle. `call_scope_tests.rs::unit_call_scope_check_answers_each_control`

## CallScope::check
- Returns no stop without a control or before the deadline. `call_scope_tests.rs::unit_call_scope_check_answers_each_control`
- Reports DeadlinePassed at a zero deadline. `call_scope_tests.rs::unit_call_scope_check_answers_each_control`
- Reports Cancelled for an already cancelled handle even at a zero deadline. `call_scope_tests.rs::unit_call_scope_check_answers_each_control`
- A later cancellation does not replace a recorded deadline. `call_scope_tests.rs::unit_call_scope_first_stop_sticks`

## CallScope::stopped
- Returns the first recorded stop. `call_scope_tests.rs::unit_call_scope_first_stop_sticks`
- Returns no stop after a clear check. `call_scope_tests.rs::unit_call_scope_check_answers_each_control`

## CallScope::note_locks_left
- Discards notes outside a scope. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`
- Records each path only once. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`

## CallScope::locks_left
- Returns paths in first-seen order for the current scope only. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`

## CallScope::note_failed_wait
- Ignores a note outside a scope. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`
- Marks the active call. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`

## CallScope::failed_wait
- A nested scope does not inherit the outer mark. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`
- The outer mark reappears after the nested scope ends. `call_scope_tests.rs::unit_call_scope_note_locks_left_keeps_each_call_its_own_list`

## CallScope::drop
- Restores the previous deadline. `call_scope_tests.rs::unit_call_scope_drop_restores_the_outer_call`
- Disarms the thread when the outermost scope ends. `call_scope_tests.rs::unit_call_scope_drop_restores_the_outer_call`

## run_under
- Default control passes through successes and errors. `run_under_tests.rs::unit_run_under_maps_each_stop`
- A zero deadline skips the call and returns DeadlinePassed. `run_under_tests.rs::unit_run_under_maps_each_stop`
- Prior cancellation skips the call and returns Cancelled. `run_under_tests.rs::unit_run_under_maps_each_stop`
- Cancellation during the call overrides success or Unavailable. `run_under_tests.rs::unit_run_under_maps_each_stop`
- Cancellation overrides an ordinary failure even if first noticed on return. `run_under_tests.rs::unit_run_under_maps_each_stop`
- A failed wait preserves Failed when cancellation is first noticed on return. `run_under_tests.rs::unit_run_under_maps_each_stop`
- A stop lists locks noted in this scope rather than those in the inner error. `run_under_tests.rs::unit_run_under_maps_each_stop`
- Noted locks do not change an unstopped success. `run_under_tests.rs::unit_run_under_maps_each_stop`
- Leaves no stop active after returning. `run_under_tests.rs::unit_run_under_maps_each_stop`

## RealGitRun::armed
- unarmed: Default control leaves the scope unarmed. `git_run_tests.rs::real_git_run_meets_contract`
- armed: A deadline arms the scope. `git_run_tests.rs::real_git_run_meets_contract`

## RealGitRun::locks_left_after
- no locks left: Returns the closure's value with no paths and notes none. `git_run_tests.rs::real_git_run_meets_contract`
- lock left: Returns the new lock with the closure's value. `git_run_tests.rs::real_git_run_meets_contract`
- stopped call notes it: The cancelled scope records the new lock. `git_run_tests.rs::real_git_run_meets_contract`

## RealGitRun::program
- program: Answers an absolute path with file stem git. `git_run_tests.rs::real_git_run_meets_contract`

## locks_noted_after
- Returns the result of the wrapped operation. `locks_noted_after_tests.rs::unit_locks_noted_after_names_new_locks_of_a_stopped_run`
- Answers the paths it noted. `locks_noted_after_tests.rs::unit_locks_noted_after_names_new_locks_of_a_stopped_run`
- Records newly created locks in supplied order when the run stops. `locks_noted_after_tests.rs::unit_locks_noted_after_names_new_locks_of_a_stopped_run`
- Omits pre-existing or absent locks. `locks_noted_after_tests.rs::unit_locks_noted_after_names_new_locks_of_a_stopped_run`
- Omits locks when unarmed or not stopped. `locks_noted_after_tests.rs::unit_locks_noted_after_names_new_locks_of_a_stopped_run`
- Omits locks if already stopped on entry. `locks_noted_after_tests.rs::unit_locks_noted_after_names_new_locks_of_a_stopped_run`
- Leaves the files in place. `locks_noted_after_tests.rs::unit_locks_noted_after_names_new_locks_of_a_stopped_run`

## git_program
- Skips empty and relative PATH entries. `git_program_tests.rs::skips_empty_and_relative_entries_and_takes_the_first_absolute_one`
- Chooses the first matching absolute entry. `git_program_tests.rs::skips_empty_and_relative_entries_and_takes_the_first_absolute_one`
- Finds nothing if only a relative entry supplies git. `git_program_tests.rs::a_git_only_in_a_relative_entry_is_not_found`
- Searches PATH again when the cached git file is gone. `git_program_tests.rs::git_program_searches_path_again_when_the_kept_file_is_gone` `git_program_tests.rs::child_git_program_searches_path_again`

## git_run
- Keeps the line ending on successful rev-parse output. `git_run_tests.rs::a_successful_call_is_its_untrimmed_stdout`
- Returns exit 128 outside a repository. `git_run_tests.rs::a_failing_call_is_its_exit`
- Both policies select the requested repository. `git_run_tests.rs::child_answers_from_its_cwd_despite_inherited_git_variables`
- Inherited GIT_DIR and GIT_WORK_TREE cannot redirect the child. `git_run_tests.rs::inherited_git_variables_are_removed_in_a_child_process`
- Overrides inherited prompt, lock and pathspec controls. `git_run_tests.rs::inherited_git_controls_are_sanitized_in_a_child_process`
- Both policies disable terminal prompts. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`
- Disable optional locks. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`
- Disable lazy fetching. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`
- Disable replacement objects. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`
- Point the graft file at /dev/null. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`
- Disable advice. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`
- Supply diff.autoRefreshIndex configuration. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`
- Remove inherited glob pathspecs. `git_run_tests.rs::child_sees_safe_git_environment_for_both_policies`

## git_run_output
- Keeps diff stdout alongside status 1. `git_run_tests.rs::git_run_output_keeps_stdout_on_a_failed_exit`
- Echoes binary stdin intact. `git_run_tests.rs::real_git_run_meets_contract`
- Keeps stderr on exit 128. `git_run_tests.rs::real_git_run_meets_contract`
- Applies environment changes in order. `git_run_tests.rs::real_git_run_meets_contract`
- Reports startup failure without an exit status. `git_run_tests.rs::real_git_run_meets_contract`
- Read errors identify the stream and cause. `git_read_failure_tests.rs::git_read_failure_names_the_stream_and_the_read_error_and_keeps_the_run`
- Reader panics identify the stream. `git_read_failure_tests.rs::git_read_failure_names_the_stream_and_the_read_error_and_keeps_the_run`
- Reader failures retain a nonzero status or signal. `git_read_failure_tests.rs::git_read_failure_names_the_stream_and_the_read_error_and_keeps_the_run`
- Reader failures mask URL credentials in arguments. `git_read_failure_tests.rs::git_read_failure_names_the_stream_and_the_read_error_and_keeps_the_run`
- Retries EAGAIN, EMFILE and ENFILE after 100 and 400 ms. `start_retry_tests.rs::only_eagain_emfile_and_enfile_are_tried_again_after_100_then_400_ms`
- Does not retry permission or missing-program errors. `start_retry_tests.rs::only_eagain_emfile_and_enfile_are_tried_again_after_100_then_400_ms`
- Reports the last OS error without an exit or signal. `start_retry_tests.rs::only_eagain_emfile_and_enfile_are_tried_again_after_100_then_400_ms`
- Masks credentials in startup failure arguments. `start_retry_tests.rs::only_eagain_emfile_and_enfile_are_tried_again_after_100_then_400_ms`
- Cancellation before or during retry prevents the next attempt. `start_retry_tests.rs::a_stopped_call_makes_no_further_try_and_answers_stopped`
- Bounded uses a ten-second stall and sixty-second cap. `git_limit_bounds_tests.rs::each_git_limit_has_its_specified_bounds`
- BoundedWrite uses the sixty-second cap with a maximum stall duration. `git_limit_bounds_tests.rs::each_git_limit_has_its_specified_bounds`
- Unlimited has no bounds. `git_limit_bounds_tests.rs::each_git_limit_has_its_specified_bounds`
- Tracks progress in bytes across both streams without altering their contents. `counted_read_tests.rs::reads_preserve_bytes_and_count_both_streams`
- Stops retrying a busy slot on deadline or cancellation. `git_slot_wait_tests.rs::the_wait_ends_on_a_stopped_call_or_a_take`
- Takes an immediately free slot on the first try. `git_slot_wait_tests.rs::the_wait_ends_on_a_stopped_call_or_a_take`
- Releasing an in-process slot reduces the occupied count by one. `in_process_place_drop_tests.rs::dropping_a_place_gives_it_back`
- Accepts a private slot directory owned by the current user. `is_private_slot_folder_tests.rs::only_our_own_owner_only_directory_is_private`
- Rejects a slot directory owned by another user. `is_private_slot_folder_tests.rs::only_our_own_owner_only_directory_is_private`
- Rejects group or other access to the slot directory. `is_private_slot_folder_tests.rs::only_our_own_owner_only_directory_is_private`
- Rejects a symlink as the slot directory. `is_private_slot_folder_tests.rs::only_our_own_owner_only_directory_is_private`
- Collects a completed reader result. `join_unless_stopped_tests.rs::a_finished_thread_joins_and_a_stopped_call_leaves_a_blocked_one`
- Abandons a blocked reader when the call stops. `join_unless_stopped_tests.rs::a_finished_thread_joins_and_a_stopped_call_leaves_a_blocked_one`

## git_run_with_input
- Returns untrimmed stdout on success. `git_reply_from_tests.rs::git_reply_from_reads_each_exit_and_error_as_its_reply`
- Keeps exit status and decodes stderr with replacement characters. `git_reply_from_tests.rs::git_reply_from_reads_each_exit_and_error_as_its_reply`
- Masks credentials in exit arguments. `git_reply_from_tests.rs::git_reply_from_reads_each_exit_and_error_as_its_reply`
- Returns a signal without an exit code for a killed process. `git_reply_from_tests.rs::git_reply_from_reads_each_exit_and_error_as_its_reply`
- Preserves Failed, Unavailable and NotAWorkingCopy. `git_reply_from_tests.rs::git_reply_from_reads_each_exit_and_error_as_its_reply`
- Maps Stopped to Unavailable. `git_reply_from_tests.rs::git_reply_from_reads_each_exit_and_error_as_its_reply`
- Returns Unavailable for a stalled bounded read. `src/wait_bounded_tests.rs::stalled_bounded_read_is_stopped`

## git_run_unlimited
- Runs add in the requested working copy while respecting ignored paths. `tests/vcs/git_vcs_commit_writes.rs::stage_all_adds_new_changed_and_deleted_files_and_leaves_ignored_ones_out`
- A failed armed wait produces Failed without an exit code. `wait_until_stopped_tests.rs::a_failed_wait_answers_failed_with_no_exit_code_armed`
- A failed unarmed wait produces Failed without an exit code. `wait_until_stopped_tests.rs::a_failed_wait_answers_failed_with_no_exit_code_unarmed`

## git_run_counted
- Returns the size of status output in bytes. `tests/vcs/git_vcs_tree_and_misc_reads.rs::listing_size`

## git_run_fixed_diff
- Returns uncolored range differences despite color.ui=always. `tests/vcs/git_vcs_commit_reads.rs::series_comparison`
- Preserves the old-to-new direction. `tests/vcs/git_vcs_commit_reads.rs::series_comparison`

## git_run_no_config
- Ignores repository trailer separators. `tests/vcs/git_vcs_tree_and_misc_reads.rs::message_trailers`
- Ignores global and system trailer separators. `tests/vcs/git_vcs_tree_and_misc_reads.rs::message_trailers`
- Works without a repository. `tests/vcs/git_vcs_tree_and_misc_reads.rs::message_trailers`
- Ignores repository trailer placement when formatting. `tests/vcs/git_vcs_object_writes.rs::message_with_trailers_formats_without_repository_config`

## git_run_signing
- Returns Unavailable when a pipe remains open past the limit with or without an armed call. `git_run_signing_tests.rs::a_pipe_held_after_git_exits_ends_at_the_limit_with_its_holder_stopped`
- Stops the process holding the pipe. `git_run_signing_tests.rs::a_pipe_held_after_git_exits_ends_at_the_limit_with_its_holder_stopped`
- Collects a completed thread result before the limit. `join_before_tests.rs::a_finished_thread_joins_and_a_blocked_one_is_left_at_until`
- Abandons a blocked thread when the limit arrives. `join_before_tests.rs::a_finished_thread_joins_and_a_blocked_one_is_left_at_until`
- An absent or future join limit does not end a wait. `join_given_up_tests.rs::given_up_only_once_until_has_come`
- An elapsed join limit ends the wait. `join_given_up_tests.rs::given_up_only_once_until_has_come`
- A stopped scope ends the join even without a time limit. `join_given_up_tests.rs::given_up_once_the_armed_call_is_stopped`
- A protected SSH key reports a passphrase failure even when the caller has a terminal. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_passphrase_key_has_no_terminal`

## git_run_lock_paths
- Resolves packed-refs.lock in the common git directory. `tests/vcs/git_vcs_under_locks.rs::move_refs_linked_worktree_uses_common_dir`
- Resolves index.lock in the linked worktree administration directory. `tests/vcs/git_vcs_under_locks.rs::set_index_linked_worktree_names_own_index_lock`

## git_run_lock_paths_full
- Lists the linked index lock first. `tests/vcs/git_vcs_under_locks.rs::sparse_off_names_index_and_config_locks_linked_worktree`
- Lists the common config lock before the linked worktree config lock. `tests/vcs/git_vcs_under_locks.rs::sparse_off_names_index_and_config_locks_linked_worktree`

## commit_with_hooks_run
- Reports the refusing hook and its exit code. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Includes both output streams on refusal. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Reports signal termination in the refusal output. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Skips commit-msg when pre-commit refuses. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Leaves the working index unchanged. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Removes the private message file. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Preserves edits and trailing newlines from commit-msg. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_uses_edited_message_byte_for_byte`
- Starts hooks with the supplied tree. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Includes changes staged by pre-commit. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Excludes unstaged edits. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Reports unmerged entries instead of creating a commit. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Does not trigger post-index-change during private index writes. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_does_not_run_post_index_change`
- Runs hooks in the bare repository directory. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_runs_hooks_in_bare_repository`

## TempIndex::make
- Provides a private index separate from the working index. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Removes the private index after success or refusal. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`

## TempIndex::env
- Supplies an absolute private index path to hooks. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`

## TempIndex::path
- The copy destination is the index subsequently read by write-tree. `tests/vcs/git_vcs_tree_writes.rs::index_as_tree_reads_staged_not_working_copy_from_any_folder`

## TempIndex::seeded
- Starts from staged rather than unstaged content. `tests/vcs/git_vcs_tree_writes.rs::index_as_tree_reads_staged_not_working_copy_from_any_folder`
- Finds the same index from a subfolder. `tests/vcs/git_vcs_tree_writes.rs::index_as_tree_reads_staged_not_working_copy_from_any_folder`
- Leaves the source index unchanged. `tests/vcs/git_vcs_tree_writes.rs::index_as_tree_reads_staged_not_working_copy_from_any_folder`

## git_check_tree
- Rejects a short id as not a revision id. `git_check_tree_tests.rs::git_check_tree_refuses_a_short_id_before_any_run`
- Accepts a full tree id. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`
- Rejects a commit id as not a tree id. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`

## git_set_index_file
- Replaces the index with the requested tree. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`
- Leaves working files unchanged. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`
- Leaves HEAD unchanged. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`
- Keeps skipped entries outside the cone. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`

## is_partial_copy
- Distinguishes a full copy from a sparse checkout for index replacement. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`

## mark_outside_cone
- Marks missing entries outside the cone as skipped. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_marks_only_absent_entries_outside_the_cone`
- Leaves present entries outside the cone unskipped. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_marks_only_absent_entries_outside_the_cone`
- Handles calls from a subfolder and copies with a sparse index. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_marks_only_absent_entries_outside_the_cone`

## git_fill_through_own_index
- Populates files when the index is absent. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_fills_a_copy_without_an_index`
- Installs an index matching HEAD. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_fills_a_copy_without_an_index`
- Leaves no installed index after an interrupted fill. `tests/vcs/git_vcs_under_locks.rs::sparse_off_repeat_after_stopped_fill_writes_every_file`
- A retry writes every file without skipped entries. `tests/vcs/git_vcs_under_locks.rs::sparse_off_repeat_after_stopped_fill_writes_every_file`

## reply_tree_id
- Accepts a full SHA-1 id ending in a line feed. `reply_tree_id_tests.rs::reply_tree_id_answers_one_full_id_line`
- Accepts a full SHA-256 id without a line feed. `reply_tree_id_tests.rs::reply_tree_id_answers_one_full_id_line`
- Reports a short answer in the write-tree failure. `reply_tree_id_tests.rs::reply_tree_id_answers_one_full_id_line`
- Preserves exit 128 with trimmed stderr. `reply_tree_id_tests.rs::reply_tree_id_answers_one_full_id_line`

## folder_entries
- Builds slash-separated paths below the root. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Omits .jj files and directories even in ignored folders. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Treats an ignored symlink as an entry rather than following it. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`

## holds_git
- Recognizes a nested repository with a .git directory. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Recognizes a linked worktree with a .git file. `tests/vcs/git_vcs_folder_ignored_folders.rs::folder_ignored_folders_matches_git`

## read_ignore_level
- Reads nested ignore rules relative to their directory. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Reads escaped leading hashes as literals. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Discards unescaped trailing spaces in patterns. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`

## walk_ignored_root
- Includes descendants of ignored directories in file mode. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Honors negation unless the parent is excluded. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Does not descend into nested repositories. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Includes matching tracked files. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Ignores rules outside the root. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`
- Lists the outermost excluded directory in folder mode. `tests/vcs/git_vcs_folder_ignored_folders.rs::folder_ignored_folders_matches_git`
- Lists an ignored nested repository without descending into it. `tests/vcs/git_vcs_folder_ignored_folders.rs::folder_ignored_folders_matches_git`
- Excludes files and symlinks from folder results. `tests/vcs/git_vcs_folder_ignored_folders.rs::folder_ignored_folders_matches_git`

## own_git_dir
- Locates the index in a regular checkout. `tests/vcs/git_vcs_is_sparse.rs::is_sparse_answers_index_states`
- Resolves a linked worktree through its .git pointer. `tests/vcs/git_vcs_is_sparse.rs::is_sparse_answers_index_states`

## read_dot_git_entry
- Classifies a .git directory as Folder. `read_dot_git_entry_tests.rs::directory_is_a_folder`
- Preserves pointer text including whitespace and extra lines. `read_dot_git_entry_tests.rs::utf8_file_is_pointer_with_text_untouched`
- Replaces invalid UTF-8 in pointers. `read_dot_git_entry_tests.rs::non_utf8_file_is_pointer_with_replacement_characters`
- Uses one replacement character for a truncated sequence. `read_dot_git_entry_tests.rs::non_utf8_truncated_sequence_has_one_replacement_character`
- Reports a missing entry as Absent. `read_dot_git_entry_tests.rs::missing_entry_is_absent`
- Reports an unreadable file as Absent. `read_dot_git_entry_tests.rs::unreadable_file_is_absent`

## unhashed_content
- Reports Missing for an absent path. `unhashed_content_tests.rs::zut_unhashed_content_classifies_missing_path`
- Reports Folder for a directory. `unhashed_content_tests.rs::zut_unhashed_content_classifies_folder`
- Leaves a regular file for hashing. `unhashed_content_tests.rs::zut_unhashed_content_leaves_file_to_hash`
- Leaves a symlink to a folder for hashing. `unhashed_content_tests.rs::zut_unhashed_content_leaves_symlink_to_folder_to_hash`
- Leaves a dangling symlink for hashing. `unhashed_content_tests.rs::zut_unhashed_content_leaves_dangling_symlink_to_hash`

## wait_bounded
- Allows a busy child to finish past the stall interval. `src/wait_bounded_tests.rs::a_child_that_keeps_running_is_waited_for_past_the_stall_bound`
- Returns Unavailable for an idle child at the stall bound. `src/wait_bounded_tests.rs::a_child_that_makes_no_progress_is_killed_after_the_stall_bound`
- Stops descendants on an armed stall. `src/wait_bounded_tests.rs::an_armed_give_up_stops_the_group`
- Returns Unavailable at the cap even for a busy child. `src/wait_bounded_tests.rs::the_cap_ends_a_child_that_never_stops_working`
- Returns the exit status for success and failure. `src/wait_bounded_tests.rs::a_child_that_exits_gives_its_status`
- A failed wait has no exit code. `src/wait_bounded_tests.rs::a_failed_wait_answers_failed_with_no_exit_code`
- Stops and reaps the child on deadline. `src/wait_bounded_tests.rs::a_stopped_call_ends_the_wait_with_no_status`
- Counts output as progress until the stream goes quiet. `src/wait_bounded_tests.rs::output_keeps_a_quiet_git_alive_past_the_stall_and_silence_stops_it`
- Activity sampling sees a busy process as runnable with increasing CPU time. `read_child_activity_tests.rs::a_process_that_works_is_runnable_and_its_cpu_time_grows`
- Activity sampling sees a sleeping process as not runnable. `read_child_activity_tests.rs::a_process_that_waits_is_not_runnable`
- A reaped process supplies no activity reading. `read_child_activity_tests.rs::a_process_that_is_gone_has_no_reading`
- An out-of-range process id supplies no activity reading. `read_child_activity_tests.rs::a_pid_beyond_the_platform_range_has_no_reading`

## GitGroup::new
- An unowned group permits stopping the individual child. `stop_failed_wait_tests.rs::an_unarmed_failed_wait_kills_git`
- An owned group permits stopping descendants after the leader exits. `stop_failed_wait_tests.rs::an_armed_failed_wait_stops_the_group`

## GitGroup::start
- Starts the Unix leader in a separate process group. `stop_failed_wait_tests.rs::an_armed_failed_wait_stops_the_group`

## GitGroup::join
- Keeps the Unix group reachable after the leader exits. `stop_failed_wait_tests.rs::an_armed_failed_wait_stops_the_group`
- Unix stops the running hook child at the deadline. `git_stop_tests.rs::deadline_stops_a_running_hook_and_its_child`
- Unix stops a child holding the pipe after hook exit. `git_stop_tests.rs::deadline_stops_a_call_whose_hook_left_a_child_on_the_pipe`
- Unix stops the hook child on cancellation. `git_stop_tests.rs::cancellation_stops_a_running_hook_and_its_child`
- Windows stops the running hook child at the deadline. `git_stop_windows_tests.rs::deadline_stops_a_running_hook_and_its_child`
- Windows stops a child holding the pipe after hook exit. `git_stop_windows_tests.rs::deadline_stops_a_call_whose_hook_left_a_child_on_the_pipe`
- Windows stops the hook child on cancellation. `git_stop_windows_tests.rs::cancellation_stops_a_running_hook_and_its_child`

## ShortenedGitBoundsReset::drop
- Leaves shortened bounds in effect until drop. `shortened_git_bounds_reset_tests.rs::unit_shortened_git_bounds_reset_clears_the_bounds_when_dropped`
- Clears the override on drop. `shortened_git_bounds_reset_tests.rs::unit_shortened_git_bounds_reset_clears_the_bounds_when_dropped`

## stop_test_repo
- Initializes a repository in which Git can run a pre-commit hook. `git_stop_tests.rs::cancellation_stops_a_running_hook_and_its_child`

## TempDir::new
- Provides an existing writable directory for the file fixture. `git_files_tests.rs::real_git_files_meets_contract`

## TempDir::join
- Locates a child beneath the temporary directory. `read_dot_git_entry_tests.rs::directory_is_a_folder`

## TempDir::drop
- Removes the folder and its contents. `test_temp_dir_tests.rs::drop_removes_the_folder_and_its_contents`

## RealGitRun::hook (through git_hook_run)
- A hook run of a missing hook with --ignore-missing exits 0 with empty stdout. `git_run_tests.rs::real_git_run_other_entry_points`
- A deadline while all slots are held prevents the hook from starting. `take_git_slot_tests.rs::deadline_while_all_slots_are_held_starts_no_git`
- A slot wait that hits its deadline reports Unavailable and records DeadlinePassed. `take_git_slot_tests.rs::child_deadline_waiting_for_slot`
- An unarmed hook run releases its slot even if a descendant holds the pipe. `take_git_slot_tests.rs::an_unarmed_call_frees_its_slot_while_a_hook_child_holds_the_pipe`
- An armed hook run holds one slot while a descendant keeps the pipe open. `take_git_slot_tests.rs::an_armed_call_keeps_its_slot_until_its_readers_end`
- A stopped hook run releases its slot. `take_git_slot_tests.rs::a_stopped_call_frees_its_slot`

## RealGitRun::counted
- Counts stdout as UTF-8 characters, not bytes, with the exit status and stderr. `git_run_tests.rs::real_git_run_other_entry_points`
- A non-UTF-8 argument answers Failed (argument is not UTF-8) before git runs. `git_run_tests.rs::real_git_run_other_entry_points`

## RealGitRun::signing
- Passes stdin through and answers git's reply. `git_run_tests.rs::real_git_run_other_entry_points`
- No stdin is an empty input. `git_run_tests.rs::real_git_run_other_entry_points`

## RealGitRun::no_config
- Runs outside any repository with the user's config ignored, the request's cwd unused. `git_run_tests.rs::real_git_run_other_entry_points`

## RealGitRun::lock_paths
- Under a control with a deadline, answers the index lock of the repository asked about. `git_run_tests.rs::real_git_run_other_entry_points`
- With no control on an unarmed thread, answers no paths. `git_run_tests.rs::real_git_run_other_entry_points`
