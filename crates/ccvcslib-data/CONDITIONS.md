## CallControl::default
- Starts without a deadline or cancellation handle. `call_control_tests.rs::unit_call_control_builders_set_what_they_say`

## CallControl::deadline
- Sets a duration. `call_control_tests.rs::unit_call_control_builders_set_what_they_say`
- Replaces a previous deadline. `call_control_tests.rs::unit_call_control_builders_set_what_they_say`

## CallControl::cancel
- Shares the supplied handle. `call_control_tests.rs::unit_call_control_builders_set_what_they_say`
- Replaces a previous handle. `call_control_tests.rs::unit_call_control_builders_set_what_they_say`

## CallControl::deadline_after
- Returns the deadline the builder set; none by default. `call_control_tests.rs::unit_call_control_builders_set_what_they_say`

## CallControl::cancel_handle
- Returns the handle the builder kept; none by default. `call_control_tests.rs::unit_call_control_builders_set_what_they_say`

## CancelHandle::new
- Starts uncancelled. `cancel_handle_tests.rs::unit_cancel_handle_is_seen_by_every_clone_and_thread`

## CancelHandle::cancel
- Cancelling a clone cancels the original. `cancel_handle_tests.rs::unit_cancel_handle_is_seen_by_every_clone_and_thread`
- Repeated cancellation leaves the handle cancelled. `cancel_handle_tests.rs::unit_cancel_handle_is_seen_by_every_clone_and_thread`

## CancelHandle::is_cancelled
- Reports false before cancellation. `cancel_handle_tests.rs::unit_cancel_handle_is_seen_by_every_clone_and_thread`
- Sees cancellation from another thread. `cancel_handle_tests.rs::unit_cancel_handle_is_seen_by_every_clone_and_thread`

## ChildActivity::PartialEq::eq
- A copy compares equal. `child_activity_tests.rs::readings_compare_by_value`
- Readings with different runnable states compare unequal. `child_activity_tests.rs::readings_compare_by_value`

## GitEnvPolicy::PartialEq::eq
- Hook compares equal to its copy. `git_env_policy_tests.rs::the_two_policies_are_distinct_values`
- Hook and Lifecycle compare unequal. `git_env_policy_tests.rs::the_two_policies_are_distinct_values`

## Lineage::depth
- Flat has depth zero. `lineage_depth_tests.rs::depth_counts_layers_above_the_base`
- An empty layer list has depth zero. `lineage_depth_tests.rs::depth_counts_layers_above_the_base`
- One layer has depth zero. `lineage_depth_tests.rs::depth_counts_layers_above_the_base`
- Three layers have depth two. `lineage_depth_tests.rs::depth_counts_layers_above_the_base`

## masked_urls
- Leaves plain arguments and scp syntax unchanged. `masked_urls_tests.rs::masked_urls_masks_each_url_up_to_its_last_at`
- Replaces user information through the last at sign with three stars. `masked_urls_tests.rs::masked_urls_masks_each_url_up_to_its_last_at`
- Masks credentials containing slashes, question marks or hashes. `masked_urls_tests.rs::masked_urls_masks_each_url_up_to_its_last_at`
- Uses the nearest scheme delimiter before credentials. `masked_urls_tests.rs::masked_urls_masks_each_url_up_to_its_last_at`
- Masks each URL separately in combined text. `masked_urls_tests.rs::masked_urls_masks_each_url_up_to_its_last_at`
- Preserves surrounding config keys, ports and paths. `masked_urls_tests.rs::masked_urls_masks_each_url_up_to_its_last_at`

## RevisionEntry::new
- Stores the supplied entry kind. `revision_entry_new_tests.rs::new_keeps_the_kind_id_and_path`
- Keeps the object ID unchanged. `revision_entry_new_tests.rs::new_keeps_the_kind_id_and_path`
- Keeps the path unchanged. `revision_entry_new_tests.rs::new_keeps_the_kind_id_and_path`
- Initializes the stored bytes from the supplied path. `revision_entry_new_tests.rs::new_keeps_the_kind_id_and_path`

## RevisionEntry::path_bytes
- Returns the stored name even when the display path changes. `revision_entry_path_bytes_tests.rs::path_bytes_keeps_the_stored_name`

## RevisionEntry::with_path_bytes
- Sets the raw bytes without changing kind, ID, display path or size. `revision_entry_with_path_bytes_tests.rs::with_path_bytes_only_changes_bytes`

## RevisionEntry::size
- Returns None for every kind built by new. `revision_entry_size_tests.rs::new_entries_have_unknown_size`

## RevisionEntry::with_size
- Sets zero or a size beyond 32 bits and can clear it to None. `revision_entry_with_size_tests.rs::with_size_only_changes_size`
- Preserves kind, object ID and path. `revision_entry_with_size_tests.rs::with_size_only_changes_size`

## RevisionEntry::kind
- Returns the original file, executable, link or nested repository kind. `revision_entry_new_tests.rs::new_keeps_the_kind_id_and_path`

## VcsError::Display::fmt
- Displays the failure message alone. `vcs_error_display_tests.rs::unit_a_failed_displays_its_message`
- Gives NotAWorkingCopy and Unavailable nonempty single-line messages. `vcs_error_display_tests.rs::unit_a_fixed_errors_display_on_one_nonempty_line`
- Distinguishes cancellation from deadline expiry. `vcs_error_display_tests.rs::unit_a_stopped_displays_its_stop_and_the_locks_left`
- Omits the lock list when empty. `vcs_error_display_tests.rs::unit_a_stopped_displays_its_stop_and_the_locks_left`
- Lists remaining lock paths in order separated by commas. `vcs_error_display_tests.rs::unit_a_stopped_displays_its_stop_and_the_locks_left`

## VcsFailure::Display::fmt
- Shows only the message without a signal. `vcs_failure_display_tests.rs::unit_v1_displays_the_message_and_the_signal_when_set`
- Appends the Git command and signal number after a nonempty message. `vcs_failure_display_tests.rs::unit_v1_displays_the_message_and_the_signal_when_set`
- Omits the separator when the message is empty. `vcs_failure_display_tests.rs::unit_v1_displays_the_message_and_the_signal_when_set`

## VcsFailure::From<&str>::from
- Preserves the borrowed message. `vcs_failure_from_str_tests.rs::unit_v1_from_str_keeps_the_message_with_no_exit_status`
- Leaves exit status unset. `vcs_failure_from_str_tests.rs::unit_v1_from_str_keeps_the_message_with_no_exit_status`

## VcsFailure::From<String>::from
- Preserves the owned message. `vcs_failure_from_string_tests.rs::unit_v1_from_string_keeps_the_message_with_no_exit_status`
- Leaves exit status unset. `vcs_failure_from_string_tests.rs::unit_v1_from_string_keeps_the_message_with_no_exit_status`

## VcsFailure::new
- Preserves plain messages. `vcs_failure_new_tests.rs::unit_v1_new_gives_message_and_status_without_args_signal_or_os_error`
- Masks credentials in URLs. `vcs_failure_new_tests.rs::unit_v1_new_gives_message_and_status_without_args_signal_or_os_error`
- Preserves the optional exit status. `vcs_failure_new_tests.rs::unit_v1_new_gives_message_and_status_without_args_signal_or_os_error`
- Starts with no arguments. `vcs_failure_new_tests.rs::unit_v1_new_gives_message_and_status_without_args_signal_or_os_error`
- Leaves the signal unset. `vcs_failure_new_tests.rs::unit_v1_new_gives_message_and_status_without_args_signal_or_os_error`
- Leaves the OS error unset. `vcs_failure_new_tests.rs::unit_v1_new_gives_message_and_status_without_args_signal_or_os_error`
