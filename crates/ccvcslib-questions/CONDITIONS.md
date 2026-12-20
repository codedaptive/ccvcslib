# ccvcslib-questions

## git_request
- Carries the folder, args, policy, env pairs, stdin and limit as given, with no control. `git_request_tests.rs::git_request_carries_each_field_and_no_control`

## git_lock_request
- Carries the policy, folder, refs and each lock flag as given, with no control. `git_lock_request_tests.rs::git_lock_request_carries_each_field_and_no_control`

## git_top_level
- Runs bounded rev-parse --show-toplevel with read config and the stored environment followed by the caller's environment. `working_copy/git_top_level_tests.rs::top_level`
- Drops the line ending, preserves trailing space and decodes non-UTF-8 output lossily. `working_copy/git_top_level_tests.rs::top_level`
- Refuses an empty answer and carries a git refusal as Failed. `working_copy/git_top_level_tests.rs::top_level`

## git_make_working_copy_at
- Refuses a non-revision id before git runs. `working_copy/git_make_working_copy_at_tests.rs::shared_copy`
- Refuses an empty, parentless or non-UTF-8 destination before git runs. `working_copy/git_make_working_copy_at_tests.rs::shared_copy`
- Refuses an existing destination, including a dangling link, without changing it or running git. `working_copy/git_make_working_copy_at_tests.rs::shared_copy`
- Reads the source top level with a bounded run, then clones quietly with --shared and --no-checkout in the absolute destination's parent, without a time limit. `working_copy/git_make_working_copy_at_tests.rs::shared_copy`
- Checks out the requested revision detached in the destination with autocrlf and detached-head advice disabled, without a time limit. `working_copy/git_make_working_copy_at_tests.rs::shared_copy`
- Stops at the first refused read, clone or checkout and returns Failed with git's words and exit status. `working_copy/git_make_working_copy_at_tests.rs::shared_copy`

## git_copy_repository_at
- Refuses a non-revision id before git runs. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Refuses an empty, parentless or non-UTF-8 destination before git runs. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Refuses an existing destination, including a dangling link, without changing it or running git. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Reads the source top level with a bounded run, then clones quietly with file protocol allowed, --no-checkout and --no-hardlinks in the destination's parent without a time limit. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Checks out the requested revision detached in the destination with autocrlf and detached-head advice disabled, without a time limit. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Stops at the first refused read, clone or checkout and returns Failed with git's words and exit status. `working_copy/git_copy_repository_at_tests.rs::independent_copy`

## git_make_repository
- Runs quiet init with hooks disabled, the stored environment and no time limit. `working_copy/git_make_repository_tests.rs::init`
- Requests only the config lock for an armed call on a folder holding .git and watches the returned locks around init. `working_copy/git_make_repository_tests.rs::init`
- Skips lock discovery when unarmed or fresh and still runs init when lock discovery fails. `working_copy/git_make_repository_tests.rs::init`
- Returns NotAWorkingCopy for a missing folder and Failed with git's words and exit status for a refusal. `working_copy/git_make_repository_tests.rs::init`

## git_make_empty_working_copy
- Refuses a revision that is not a full object id before running git. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Refuses a short ref, non-branch ref, empty branch name or option-like branch name before running git. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Refuses an empty or non-UTF-8 destination, an existing destination including a dangling link, or a missing parent before running git. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Checks the destination without following links and its parent as a followed folder. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Requests the new worktree HEAD lock and, for a branch, the branch lock, and watches the returned locks around creation. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Runs worktree add --no-checkout detached or with -b and the short branch name, with the stored environment and no time limit. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Returns Failed with git's words and exit status on refusal. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`

## git_remove_working_copy
- Refuses an empty or non-UTF-8 copy path before running git. `working_copy/git_remove_working_copy_tests.rs::remove`
- Makes the copy path absolute and passes it after -- to worktree remove with the stored environment and no time limit. `working_copy/git_remove_working_copy_tests.rs::remove`
- Supplies --force only when even_with_changes is true. `working_copy/git_remove_working_copy_tests.rs::remove`
- Returns Failed with git's words and exit status when removal is refused. `working_copy/git_remove_working_copy_tests.rs::remove`

## git_check_tree
- Rejects a short revision before any run. `changes/git_check_tree_tests.rs::working_copy_run_tree_check`
- Checks the stored object type with unlimited cat-file, accepts a tree, refuses a commit and translates git refusal. `changes/git_check_tree_tests.rs::working_copy_run_tree_check`

## git_set_index_file
- Rejects empty and short revisions before any run and non-tree objects before reset. `changes/git_set_index_file_tests.rs::working_copy_run_git_set_index_file`
- Checks the tree under the stored environment, then resets the named index with the supplied config and propagates refusal. `changes/git_set_index_file_tests.rs::working_copy_run_git_set_index_file`

## git_set_index
- Rejects empty and short revisions before requesting locks. `changes/git_set_index_tests.rs::working_copy_run_git_set_index`
- Holds the index lock span across tree validation and reset, uses the stored environment without extra config and propagates refusal. `changes/git_set_index_tests.rs::working_copy_run_git_set_index`

## git_write_paths_from
- Rejects invalid revision ids, empty paths and NUL-containing paths before any run. `changes/git_write_paths_from_tests.rs::working_copy_run_restore`
- Checks the tree even for an empty path list and rejects missing paths before restore. `changes/git_write_paths_from_tests.rs::working_copy_run_restore`
- Lists and prefetches literal paths before locked overlay restore and propagates refusal. `changes/git_write_paths_from_tests.rs::working_copy_run_restore`

## prefetch_missing_blobs
- Lists recursively and batch-checks blob ids with lazy fetch disabled, stopping for no blobs or no missing blobs. `reads/prefetch_missing_blobs_tests.rs::working_copy_run_prefetch`
- Skips absent or disabled promisors, refuses unusable remote names and propagates config errors other than exit one. `reads/prefetch_missing_blobs_tests.rs::working_copy_run_prefetch`
- Fetches only missing ids on stdin under the shallow lock with the caller environment and propagates refusal. `reads/prefetch_missing_blobs_tests.rs::working_copy_run_prefetch`

## git_move_working_copy
- Rejects invalid source before any run and invalid target after the source tree check. `working_copy/git_move_working_copy_tests.rs::working_copy_run_move`
- Refreshes under the index lock, dry-runs without locks and moves under the index lock only after a successful check. `working_copy/git_move_working_copy_tests.rs::working_copy_run_move`
- Reports all blockers after a recognized dry-run or write refusal and translates other failures. `working_copy/git_move_working_copy_tests.rs::working_copy_run_move`

## git_move_refusal_paths
- Reads changed, staged and tagged working-copy paths in order with the stored environment and propagates refusal. `working_copy/git_move_refusal_paths_tests.rs::working_copy_run_blockers`
- Includes the named blocker and overlapping local changes, excludes deleted files and returns sorted paths. `working_copy/git_move_refusal_paths_tests.rs::working_copy_run_blockers`

## git_fill_working_copy
- Resets the index without sparse checkout and checks out all entries ignoring skip-worktree bits, both under the index lock. `working_copy/git_fill_working_copy_tests.rs::working_copy_run_fill`
- Propagates either refusal and skips checkout when reset fails. `working_copy/git_fill_working_copy_tests.rs::working_copy_run_fill`

## git_choose_paths
- Refuses unusable cone paths before any run or file access. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Requests the index lock only and wraps the set and fill writes with it. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Sends sparse-checkout set --cone -- with the supplied paths, literal pathspecs first, stored environment and unlimited limit. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Reads the index path with rev-parse and checks its existence relative to the working copy. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Returns success without read-tree when the index exists. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Runs read-tree -m -u HEAD when the index is absent. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Returns git's refusal without reading the index. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`

## git_add_paths
- Refuses unusable cone paths before any run. `sparse/git_add_paths_tests.rs::git_add_paths_requests`
- Requests the index lock only and wraps the add write with it. `sparse/git_add_paths_tests.rs::git_add_paths_requests`
- Sends sparse-checkout add -- with the supplied paths, literal pathspecs first, stored environment and unlimited limit. `sparse/git_add_paths_tests.rs::git_add_paths_requests`
- Returns git's refusal with its exit status. `sparse/git_add_paths_tests.rs::git_add_paths_requests`

## git_sparse_off
- Requests index, config and worktree config locks and propagates a lock read failure. `sparse/git_sparse_off_tests.rs::git_sparse_off_requests`
- Sends the bounded rev-parse index read with the stored environment and propagates its failure before file access. `sparse/git_sparse_off_tests.rs::git_sparse_off_requests`

## git_remote_refs
- Refuses empty, dash-led and NUL-containing remotes before any run. `remotes/git_remote_refs_tests.rs::git_remote_refs_contract`
- Refuses a dash-led pattern before any run. `remotes/git_remote_refs_tests.rs::git_remote_refs_contract`
- Sends patterns in order on an unlimited stored-object read. `remotes/git_remote_refs_tests.rs::git_remote_refs_contract`
- Without patterns keeps all refs including HEAD in git order. `remotes/git_remote_refs_tests.rs::git_remote_refs_contract`
- Drops peeled lines with or without patterns, keeping the tag id. `remotes/git_remote_refs_tests.rs::git_remote_refs_contract`
- An unknown remote fails with exit 128. `remotes/git_remote_refs_tests.rs::git_remote_refs_contract`

## git_remote_push_urls
- Refuses empty, dash-led and NUL-containing remotes before any run. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- Requests all push URLs in one bounded configuration read without lazy fetching. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- Returns resolved URLs in git order. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- Keeps the remote name when git reports it instead of a URL. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- An unknown remote fails with exit 2. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`

## git_fetch_ref
- Refuses empty, dash-led and NUL-containing remotes before lock discovery. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Refuses incomplete source or destination names before lock discovery. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Requests destination and shallow locks and monitors them around the fetch. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Forces only the requested ref without a time limit and answers Fetched. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- The missing remote ref answers MissingSource without another write. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Other exit 128 failures keep git's error. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`

## git_push_refs
- No pushes skips all validation and runs and answers an empty report. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Refuses invalid labels before a run; passes allowed labels only to push. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Refuses empty, dash-led and NUL-containing remotes before a run. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Refuses refspec syntax in a ref before a run. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Refuses a duplicate ref by name before a run. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Refuses deletion without At under either other check before a run. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Unarmed calls skip config and lock discovery. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Armed calls read bounded config then monitor the mapped tracking locks. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- One unlimited porcelain push uses the remote name or path as given. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- FastForwardOnly sends no lease and recognizes NotFastForward. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- MustNotExist sends an empty lease and recognizes Stale. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- At deletion sends the expected id and an empty source, and may be Stale. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Reports Pushed, UpToDate and refusals in request order even on nonzero exit. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Atomic push uses --atomic and preserves atomic push failed beside the cause. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Unsupported atomic push fails without retry. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Local hook failure keeps stderr rather than returning a report. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- HookDeclined carries remote messages; successful and atomic reports also keep messages. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Splits remote lines on CR and LF, keeping empty lines and indentation but not git diagnostics or padding. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- Masks URL credentials in messages. `remotes/git_push_refs_tests.rs::git_push_refs_contract`

## git_hooks_folder
- Requests the absolute hooks path then core.hooksPath with bounded read settings. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Returns the folder from git's answer line. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Exit 0 strips only one final LF from the setting. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- A configured empty value stays present. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Exit 1 means unset. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Other exits keep git's error and status. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Rejects a non-UTF-8 setting. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`

## git_commit_with_hooks
- Refuses a short tree id before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses a short parent id before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses an invalid author before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses an invalid committer before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses a NUL in the message before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Returns the hook refusal without committing. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Commits with the message commit-msg left. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_uses_edited_message_byte_for_byte`

## git_commit_with_hooks_signed_if_configured
- Refuses a short tree id before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses a short parent id before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses an invalid author before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses an invalid committer before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses a NUL in the message before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Invalid signing configuration fails before hooks. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_bad_boolean`
- Signs the hooked tree and message when enabled. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_signed`
- A refusal prevents signing. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_refused`
- Reports a signer failure after hooks pass. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_signer_fails`

## commit_with_hooks_run
- Reports the refusing hook and its exit code. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Includes stdout then stderr as lossy text on refusal. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Reports signal termination in the refusal output. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Skips commit-msg when pre-commit refuses. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Leaves the working index unchanged. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Removes the private message file. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Preserves edits and trailing newlines from commit-msg. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`
- Starts hooks with the supplied tree. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Includes changes staged by pre-commit. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Excludes unstaged edits. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Reports unmerged entries instead of creating a commit. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Does not trigger post-index-change during private index writes. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_does_not_run_post_index_change`
- Runs hooks in the bare repository directory. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_runs_hooks_in_bare_repository`
- Sends the hook request with only the index pairs. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Exit 0 permits the next step. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- No exit code fails with arguments and signal. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Propagates runner errors. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Reports a message read failure. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`
- Rejects a non-UTF-8 hooked message. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`
- Rejects NUL in the hooked message. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`

## read_request
- read defaults: Prefixes diff.autoRefreshIndex=false and sets the stored-object and read environment, no stdin, bounded. `read_request_tests.rs::prefixes_read_config_and_sets_stored_object_and_read_environment`

## git_added_lines
- Invalid base: refuses before running git. `changes/git_added_lines_tests.rs::added_lines_requests_and_answers`
- Valid base: requests zero-context diff with paths after `--`, parses line ranges and maps a repository error. `changes/git_added_lines_tests.rs::added_lines_requests_and_answers`

## git_changed_between
- Either ID invalid: refuses before running git. `changes/git_changed_between_tests.rs::changed_between_requests_and_answers`
- Valid IDs: requests no-renames name-status, parses deletion and addition, and maps a repository error. `changes/git_changed_between_tests.rs::changed_between_requests_and_answers`

## git_changes
- Invalid revision ID: refuses before any request. `changes/git_changes_tests.rs::changes_resolves_parent_before_status_and_optional_patch`
- LastRevision: absent parent answers None; lookup or status failure propagates; empty status skips the patch; patch failure preserves paths; successful patch preserves text. `changes/git_changes_tests.rs::changes_resolves_parent_before_status_and_optional_patch`

## git_dirty_paths
- Prefix or status fails: returns the failed request's error; otherwise trims the prefix and returns paths below it. `changes/git_dirty_paths_tests.rs::dirty_paths_requests_and_answers`

## git_index_entries
- Whole-index listing: requests stage and full names, reads kind, ID and stage, and maps a repository error. `changes/git_index_entries_tests.rs::index_entries_requests_and_answers`

## git_tracked_changes
- Tracked-only status: empty is false, a record is true, and a repository failure is an error. `changes/git_tracked_changes_tests.rs::tracked_changes_requests_and_answers`

## git_tracked_diff
- HEAD exit 1: asks for the empty tree with empty stdin, then diffs against that tree; hash failure propagates. Other HEAD failures do not fall back. `changes/git_tracked_diff_tests.rs::tracked_diff_uses_empty_input_only_for_unborn_head`

## git_tracked_entries
- Whole-index tagged listing: reads a skip-worktree link and maps a repository error. `changes/git_tracked_entries_tests.rs::tracked_entries_requests_and_answers`

## git_tracks_path
- Unusable path: refuses before any request. `changes/git_tracks_path_tests.rs::tracks_path_requests_and_answers`
- Literal path: passes a leading dash and wildcard after `--` with literal pathspecs; output means true, empty means false, repository failure is an error. `changes/git_tracks_path_tests.rs::tracks_path_requests_and_answers`

## git_uncommitted_diff
- Resolved HEAD: pins file modes, preserves binary output and maps diff failure. `changes/git_uncommitted_diff_tests.rs::git_uncommitted_diff_mode_and_bytes`

## git_uncommitted_diff_as_stored
- Resolved HEAD: leaves file mode unpinned, preserves binary output and maps diff failure. `changes/git_uncommitted_diff_as_stored_tests.rs::git_uncommitted_diff_as_stored_mode_and_bytes`

## git_untracked_entries
- Unlimited untracked listing: excludes ignored paths, reads NUL-separated names and maps a repository error. `changes/git_untracked_entries_tests.rs::untracked_entries_requests_and_answers`

## git_working_copy_changes
- Whole-copy status: separates changed, untracked and conflicted records, accepts clean output and maps a repository error. `changes/git_working_copy_changes_tests.rs::working_copy_changes_requests_and_answers`

## git_working_tree_diff
- Invalid base: refuses before git runs. `changes/git_working_tree_diff_tests.rs::working_tree_diff_requests_and_answers`
- Valid base: asks for unlimited binary diff, preserves bytes and maps a repository error. `changes/git_working_tree_diff_tests.rs::working_tree_diff_requests_and_answers`

## staged_listing
- Recursive listing: success stops after one request; failure retries without recursion and uses the second answer or error. `changes/staged_listing_tests.rs::staged_listing_retries_without_recursion`

## git_resolve_revision
- Option-like name: returns None without a request. `reads/git_resolve_revision_tests.rs::resolve_revision_peels_only_non_options`
- Other names: verifies the peeled commit, trims the ID, distinguishes exit 1 from repository failure and rejects blank success. `reads/git_resolve_revision_tests.rs::resolve_revision_peels_only_non_options`

## git_nested_repositories
- Staged listing: keeps only gitlinks in order regardless of status tag and propagates listing failure. `working_copy/git_nested_repositories_tests.rs::nested_repositories_keeps_only_gitlinks_in_listing_order`

## fixed_diff_request
- Fixed diff settings: Preserves literal config and environment ordering, caller overrides, stdin, policy and the bounded limit. `commits/fixed_diff_request_tests.rs::fixed_diff_request_preserves_order_and_input`

## git_change_identity
- Invalid commit: Refuses an abbreviated id before any run. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`
- Empty patch: Returns None without running patch-id. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`
- Nonempty patch: Sends fixed diff flags and commit attributes, then passes the exact patch bytes to stable patch-id and reads its id. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`
- Git failure: Preserves the exit status from either run. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`

## git_commit_details
- Invalid commit: Refuses an abbreviated id before any run. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`
- Noncommit object: Refuses a tag without asking for log output. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`
- Stored commit: Requests bounded batch and log reads with stored-object settings and combines the stored message and tree with the logged persons. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`
- Git failure: Preserves the batch or log exit status. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`

## git_commit_signature
- Invalid commit: Refuses an abbreviated id before any run and a tag before the log run. `commits/git_commit_signature_tests.rs::git_commit_signature_requests_and_answers`
- Signature verdict: Reads good signer and key fields and distinguishes unsigned from an unchecked signed commit using the stored header and stderr. `commits/git_commit_signature_tests.rs::git_commit_signature_requests_and_answers`
- Git failure: Preserves exit status and distinguishes a missing working copy. `commits/git_commit_signature_tests.rs::git_commit_signature_requests_and_answers`

## git_commits_between
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_commits_between_tests.rs::git_commits_between_requests_and_answers`
- Walk: Requests oldest-first topological order excluding the base and returns ordered revisions or an empty list. `commits/git_commits_between_tests.rs::git_commits_between_requests_and_answers`
- Unknown endpoint: Preserves exit 128. `commits/git_commits_between_tests.rs::git_commits_between_requests_and_answers`

## git_common_ancestor
- Option-like name: Answers None without running git. `commits/git_common_ancestor_tests.rs::git_common_ancestor_requests_and_answers`
- Named comparison: Requests merge-base against HEAD and returns the revision, None on exit 1 or failure on exit 128. `commits/git_common_ancestor_tests.rs::git_common_ancestor_requests_and_answers`

## git_first_parent_line
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_first_parent_line_tests.rs::git_first_parent_line_requests_and_answers`
- Walk: Requests oldest-first first-parent traversal excluding the base and returns ordered revisions or an empty list. `commits/git_first_parent_line_tests.rs::git_first_parent_line_requests_and_answers`
- Unknown endpoint: Preserves exit 128. `commits/git_first_parent_line_tests.rs::git_first_parent_line_requests_and_answers`

## git_is_ancestor
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_is_ancestor_tests.rs::git_is_ancestor_requests_and_answers`
- Reachability: Requests merge-base with is-ancestor and distinguishes success, exit 1 and exit 128. `commits/git_is_ancestor_tests.rs::git_is_ancestor_requests_and_answers`

## git_merge_base
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_merge_base_tests.rs::git_merge_base_requests_and_answers`
- Common history: Requests both ids and returns the revision, None on exit 1 or failure on exit 128. `commits/git_merge_base_tests.rs::git_merge_base_requests_and_answers`

## git_message_trailers
- Trailer read: Sends the message unchanged to no-config interpret-trailers with parse and no-divider, and returns ordered pairs. `commits/git_message_trailers_tests.rs::git_message_trailers_requests_and_answers`
- Failure: Distinguishes a git exit from a run-folder failure without an exit status. `commits/git_message_trailers_tests.rs::git_message_trailers_requests_and_answers`

## git_message_with_trailers
- Invalid input: Refuses NUL messages, unusable keys and line breaks or NUL in values without asking git. `commits/git_message_with_trailers_tests.rs::git_message_with_trailers_refuses_before_any_run`
- Formatting: Sends ordered trailer arguments and unchanged stdin without config, including the empty trailer list, and retains the final newline. `commits/git_message_with_trailers_tests.rs::git_message_with_trailers_requests_and_answers`
- Failure: Distinguishes a git exit from a run-folder failure without an exit status. `commits/git_message_with_trailers_tests.rs::git_message_with_trailers_requests_and_answers`

## git_revision_distance
- Invalid endpoints: Rejects an option or revision expression before any run. `commits/git_revision_distance_tests.rs::git_revision_distance_requests_and_answers`
- Count: Accepts abbreviated ids, requests the symmetric range and reads the count or exit failure. `commits/git_revision_distance_tests.rs::git_revision_distance_requests_and_answers`

## git_series_comparison
- Invalid endpoints: Refuses an abbreviated id in each of the four positions before any run. `commits/git_series_comparison_tests.rs::git_series_comparison_requests_and_answers`
- Comparison: Requests both ranges without color or a single attribute source, replaces invalid UTF-8 and preserves exit failure. `commits/git_series_comparison_tests.rs::git_series_comparison_requests_and_answers`
- On git: returns uncolored range differences despite color.ui=always. `tests/vcs/git_vcs_commit_reads.rs::series_comparison`
- On git: preserves the old-to-new direction. `tests/vcs/git_vcs_commit_reads.rs::series_comparison`

## git_can_replay
- Capability: Probes the named program and maps present and missing usage to true and false. `replay/git_can_replay_tests.rs::git_can_replay_requests_and_answers`
- Failure: Propagates failed usage and unavailable program answers. `replay/git_can_replay_tests.rs::git_can_replay_requests_and_answers`

## git_replay_usage
- Kept answers: Reuses present and missing answers for the same program across directories, asking only Program on the second call. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`
- Failed probe: Asks again for the same program after a failed answer. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`
- Unavailable program: Asks for no output when program lookup fails. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`
- Probe request: Uses bounded replay help with stored-object environment and no stdin. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`

## git_tree_entry
- Invalid input: Refuses an abbreviated tree, empty path, trailing slash or NUL before any run, and non-Unicode paths on Windows. `trees/git_tree_entry_tests.rs::git_tree_entry_requests_and_answers`
- Literal path: Requests a leading-dash wildcard literally and preserves non-UTF-8 path bytes on Unix. `trees/git_tree_entry_tests.rs::git_tree_entry_requests_and_answers`
- Entry: Returns the link itself, None for absent output or the git exit failure. `trees/git_tree_entry_tests.rs::git_tree_entry_requests_and_answers`

## git_bytes_only_reached_by
- empty and invalid refs: Returns zero for no refs and refuses non-full names, revision expressions, globs, whitespace and NUL before running git. `reads/git_bytes_only_reached_by_tests.rs::bytes_only_reached_by_requests_and_answers`
- disk usage: Sends ordered exclusions and positive refs, parses a decimal count, rejects invalid and overflowing counts and preserves the unknown-ref failure. `reads/git_bytes_only_reached_by_tests.rs::bytes_only_reached_by_requests_and_answers`

## git_file_at_revision
- refusals: Rejects invalid revision ids before considering option-like paths and answers None for an option-like path without running git. `reads/git_file_at_revision_tests.rs::file_at_revision_requests_and_answers`
- text: Requests the directory-relative object, preserves whitespace, replaces invalid UTF-8 and distinguishes absence from repository errors. `reads/git_file_at_revision_tests.rs::file_at_revision_requests_and_answers`

## git_file_bytes_at_revision
- refusals: Checks revision ids before option-like paths without running git. `reads/git_file_bytes_at_revision_tests.rs::file_bytes_at_revision_requests_and_answers`
- bytes: Requests the directory-relative object with quoting disabled, retains raw bytes and distinguishes absence from repository errors. `reads/git_file_bytes_at_revision_tests.rs::file_bytes_at_revision_requests_and_answers`

## git_file_kind_settings
- settings: Requests Boolean configuration records and reads the last value per key. `reads/git_file_kind_settings_tests.rs::file_kind_settings_requests_and_answers`
- exits: Exit 1 supplies platform defaults and a bad Boolean preserves git's failure. `reads/git_file_kind_settings_tests.rs::file_kind_settings_requests_and_answers`

## git_files_at_revision
- revision refusal: Invalid revision ids never reach git. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`
- tree listing: Requests the full recursive NUL-delimited tree and reads the executable entry or repository error. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`

## git_listing_size
- refusals: Rejects incomplete or invalid revision ids and option-like or NUL-containing paths before running git. `reads/git_listing_size_tests.rs::listing_size_requests_and_answers`
- counted requests: Each listing variant requests its exact command with paging and colour disabled, literal paths, no lazy fetch and a bounded count. `reads/git_listing_size_tests.rs::listing_size_requests_and_answers`
- outcomes: Returns the successful count, maps a repository error, preserves runner unavailability and retains failed exit details. `reads/git_listing_size_tests.rs::listing_size_requests_and_answers`

## git_revision
- environment: Requests HEAD with stored-object variables followed by the caller's read environment or no additional variables for writes. `reads/git_revision_tests.rs::revision_requests_and_answers`
- answer: Trims the revision, rejects an empty answer and preserves NotAWorkingCopy. `reads/git_revision_tests.rs::revision_requests_and_answers`

## git_stored_contents
- refusals: Empty input returns no objects and an invalid id refuses the whole batch before git runs. `reads/git_stored_contents_tests.rs::stored_contents_requests_and_answers`
- batch: Sends ordered newline-delimited ids on stdin with unlimited duration and stored-object read variables, reads binary contents and rejects missing objects. `reads/git_stored_contents_tests.rs::stored_contents_requests_and_answers`

## git_system_version
- version: Requests git version, retains the vendor suffix and compares the numeric version with the write floor. `reads/git_system_version_tests.rs::system_version_requests_and_answers`
- errors: Rejects malformed, empty and non-UTF-8 replies and preserves unavailability. `reads/git_system_version_tests.rs::system_version_requests_and_answers`

## git_is_valid_ref_name
- local rejection: Empty, option-like, non-full and NUL-containing names return false without git. `refs/git_is_valid_ref_name_tests.rs::is_valid_ref_name_requests_and_answers`
- git validation: Requests check-ref-format, maps success and exit 1 to true and false and preserves other failures. `refs/git_is_valid_ref_name_tests.rs::is_valid_ref_name_requests_and_answers`

## git_ref_value
- name refusal: A non-full name fails without git. `refs/git_ref_value_tests.rs::ref_value_requests_and_answers`
- exact lookup: Requests verified full-name lookup with caller-specific environment and distinguishes a matching id, a missing ref and a repository error. `refs/git_ref_value_tests.rs::ref_value_requests_and_answers`

## git_refs_under
- prefix refusal: A nonempty prefix outside refs fails without git. `refs/git_refs_under_tests.rs::refs_under_requests_and_answers`
- matching: Requests an unlimited ref listing, preserves order for an empty prefix, filters partial names and returns no unmatched refs. `refs/git_refs_under_tests.rs::refs_under_requests_and_answers`

## git_checked_out
- branch and revision: Requests both headers in one status run and distinguishes attached, detached and unborn states. `working_copy/git_checked_out_tests.rs::checked_out_requests_and_answers`
- errors: Rejects an undisplayable HEAD and distinguishes repository errors from other failed exits. `working_copy/git_checked_out_tests.rs::checked_out_requests_and_answers`

## git_own_store
- path: Requests the absolute git directory and removes one trailing newline without trimming spaces. `working_copy/git_own_store_tests.rs::own_store_requests_and_answers`
- errors: Rejects empty and invalid UTF-8 paths and preserves NotAWorkingCopy. `working_copy/git_own_store_tests.rs::own_store_requests_and_answers`

## git_shared_store
- path: Requests the common directory, joins relative paths without canonicalization and retains absolute paths. `working_copy/git_shared_store_tests.rs::shared_store_requests_and_answers`
- errors: Rejects empty and invalid UTF-8 paths and preserves NotAWorkingCopy. `working_copy/git_shared_store_tests.rs::shared_store_requests_and_answers`

## git_sibling_working_copies
- listing: Requests porcelain worktree records and preserves ordered roots, revisions and attached or detached branch state. `working_copy/git_sibling_working_copies_tests.rs::sibling_working_copies_requests_and_answers`
- repository error: Returns NotAWorkingCopy outside a repository. `working_copy/git_sibling_working_copies_tests.rs::sibling_working_copies_requests_and_answers`

## git_working_copy_root
- path: Requests the top-level directory and removes exactly one trailing newline. `working_copy/git_working_copy_root_tests.rs::working_copy_root_requests_and_answers`
- errors: Rejects empty and invalid UTF-8 paths and preserves NotAWorkingCopy. `working_copy/git_working_copy_root_tests.rs::working_copy_root_requests_and_answers`

## git_partial_paths
- cone listing: Requests forced cone mode then raw patterns, reads ordered folders and empty cones and rejects identical nonempty output as non-cone. `sparse/git_partial_paths_tests.rs::partial_paths_requests_and_answers`
- failures: Stops after a failed first request and preserves errors from either run. `sparse/git_partial_paths_tests.rs::partial_paths_requests_and_answers`
