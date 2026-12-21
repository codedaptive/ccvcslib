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
- Uses the named index and supplied config for the sparse read and cone runs at the resolved top, marking only absent outside entries. `changes/git_set_index_file_tests.rs::private_index_marks_only_missing_outside_paths_from_the_top`

## git_set_index
- Rejects empty and short revisions before requesting locks. `changes/git_set_index_tests.rs::working_copy_run_git_set_index`
- Holds the index lock span across tree validation and reset, uses the stored environment without extra config and propagates refusal. `changes/git_set_index_tests.rs::working_copy_run_git_set_index`
- Stops after an unset sparse setting and skips update-index when the only outside file is present. `changes/git_set_index_tests.rs::set_index_stops_at_unset_sparse_config_or_present_outside_file`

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
- Reads the sparse setting with the stored environment and bounded limit for an existing index, then disables a partial copy without a time limit. `sparse/git_sparse_off_tests.rs::sparse_off_disables_a_partial_copy_with_an_existing_index`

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
- Creates separate temporary folders for the index and message, writes the supplied message and removes both folders on return. `commits/commit_with_hooks_run_tests.rs::hooks_use_private_index_and_message_folders`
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
- Revision: copies the index named by git, uses the copy for both diff passes and removes its folder. `changes/git_changes_tests.rs::changes_uses_one_private_index_for_both_passes`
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

## git_files
- Lists gitlinks as nested repositories. `changes/git_files_tests.rs::files_requests_and_answers`
- Lists ordinary staged entries as tracked. `changes/git_files_tests.rs::files_requests_and_answers`
- Drops a missing skip-worktree file. `changes/git_files_tests.rs::files_requests_and_answers`
- Keeps a present skip-worktree file. `changes/git_files_tests.rs::files_requests_and_answers`
- Splits untracked names on NUL and drops empty entries. `changes/git_files_tests.rs::files_requests_and_answers`
- Returns a staged listing failure without asking for untracked files. `changes/git_files_tests.rs::files_requests_and_answers`
- Returns an untracked listing failure instead of a partial answer. `changes/git_files_tests.rs::files_requests_and_answers`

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
- Entry: Returns the link itself, None for absent output and Failed for the git exit failure. `trees/git_tree_entry_tests.rs::git_tree_entry_requests_and_answers`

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
- tree listing: Requests the full recursive NUL-delimited tree with -l in one run or returns the repository error. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`
- sizes: Reads byte sizes for files, executables and links, and None for nested repositories. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`
- malformed size: Returns Failed naming the record without another request. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`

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

## unhashed_content
- Reports Missing for an absent path. `unhashed_content_tests.rs::classifies_without_following_links`
- Reports Folder for a directory. `unhashed_content_tests.rs::classifies_without_following_links`
- Leaves a regular file for hashing. `unhashed_content_tests.rs::classifies_without_following_links`
- Leaves a symlink to a folder for hashing. `unhashed_content_tests.rs::classifies_without_following_links`
- Leaves a dangling symlink for hashing. `unhashed_content_tests.rs::classifies_without_following_links`

## path_contents_at
- Runs no git for empty input. `path_contents_at_tests.rs::batches_only_paths_needing_hashes`
- Skips hashing when all paths are missing or folders. `path_contents_at_tests.rs::batches_only_paths_needing_hashes`
- Batches files and links as C-quoted stdin in one bounded read at the top. `path_contents_at_tests.rs::batches_only_paths_needing_hashes`
- Interleaves ids, Missing and Folder in input order. `path_contents_at_tests.rs::batches_only_paths_needing_hashes`
- Fails on the wrong id count. `path_contents_at_tests.rs::batches_only_paths_needing_hashes`
- Fails the whole answer on a hash failure. `path_contents_at_tests.rs::batches_only_paths_needing_hashes`
- Off Unix refuses invalid UTF-8 before hashing. `path_contents_at_tests.rs::batches_only_paths_needing_hashes`

## git_config_origin
- Refuses a leading dash before git. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Refuses NUL before git. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Refuses LF before git. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Refuses CR before git. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Reads scope, origin and value with bounded config and no injected -c. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Returns an absolute origin without a second read. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Preserves empty and multiline values. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Reads all four file scopes. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Joins relative origins to the top from a second bounded read under the same policy. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Uses the absolute directory for exit 128 requiring a work tree. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Uses the absolute directory for exit 128 outside a repository. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Reports other top-level failures. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Rejects an empty top level. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Returns None for silent exit 1. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Reports exit 1 with stderr. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Reports other config exits. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Returns NotAWorkingCopy for a missing directory. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Rejects incomplete records. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Rejects unknown scopes. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Rejects non-file origins. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Rejects non-UTF-8 values. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
- Rejects non-UTF-8 paths. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`

## git_uncommitted_paths
- Asks bounded NUL-delimited status for all paths under the directory without renames. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`
- Stops on clean status with no further reads. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`
- Reports NotAWorkingCopy outside a repository. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`
- Propagates other status failures. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`

## read_dot_git_entry
- Classifies a .git directory as Folder. `read_dot_git_entry_tests.rs::reads_entry`
- Preserves pointer text including whitespace and extra lines. `read_dot_git_entry_tests.rs::reads_entry`
- Replaces invalid UTF-8 in pointers. `read_dot_git_entry_tests.rs::reads_entry`
- Uses one replacement character for a truncated sequence. `read_dot_git_entry_tests.rs::reads_entry`
- Reports a missing entry as Absent. `read_dot_git_entry_tests.rs::reads_entry`
- Reports an unreadable file as Absent. `read_dot_git_entry_tests.rs::reads_entry`

## own_git_dir
- Locates the index in a regular checkout. `own_git_dir_tests.rs::resolves_entry`
- Resolves a linked worktree through its .git pointer. `own_git_dir_tests.rs::resolves_entry`
- Returns no folder for a missing entry. `own_git_dir_tests.rs::resolves_entry`
- Returns no folder for a pointer without a target. `own_git_dir_tests.rs::resolves_entry`

## git_own_repository
- A missing or dangling entry is None. `git_own_repository_tests.rs::classifies_entry`
- A folder is Embedded, including through a link. `git_own_repository_tests.rs::classifies_entry`
- Follows a link to a pointer file. `git_own_repository_tests.rs::classifies_entry`
- Unreadable pointers and text without a target are Embedded. `git_own_repository_tests.rs::classifies_entry`
- Submodule pointers alone are Embedded. `git_own_repository_tests.rs::classifies_entry`
- A .git/worktrees/ target is OtherWorkingCopy. `git_own_repository_tests.rs::classifies_entry`
- Requires a complete .git component and a separator after worktrees. `git_own_repository_tests.rs::classifies_entry`
- Accepts exactly one nonempty module component before worktrees. `git_own_repository_tests.rs::classifies_entry`
- Accepts Windows separators. `git_own_repository_tests.rs::classifies_entry`
- Decodes invalid bytes lossily before parsing. `git_own_repository_tests.rs::classifies_entry`
- Allows the target on the next line. `git_own_repository_tests.rs::classifies_entry`
- A link to a device is None. `tests/vcs/git_vcs_working_copy_reads.rs::symlink_to_neither_file_nor_folder_is_none`

## git_worktree_link
- Checks presence without following links; missing is Absent. `git_worktree_link_tests.rs::locates_worktree`
- A folder or link to one is Folder. `git_worktree_link_tests.rs::locates_worktree`
- A dangling link is Unknown. `git_worktree_link_tests.rs::locates_worktree`
- Unreadable files are Unknown. `git_worktree_link_tests.rs::locates_worktree`
- Requires a target on the first gitdir line. `git_worktree_link_tests.rs::locates_worktree`
- Resolves the admin folder by name even when removed. `git_worktree_link_tests.rs::locates_worktree`
- Resolves the common folder relative to admin using the trimmed first line. `git_worktree_link_tests.rs::locates_worktree`
- Missing, unreadable or empty commondir gives no common folder. `git_worktree_link_tests.rs::locates_worktree`

## git_mid_rewrite
- No entry or unreadable entry answers false. `git_mid_rewrite_tests.rs::checks_own_locks`
- An unlocked git folder answers false. `git_mid_rewrite_tests.rs::checks_own_locks`
- An index lock alone answers true. `git_mid_rewrite_tests.rs::checks_own_locks`
- A HEAD lock alone answers true. `git_mid_rewrite_tests.rs::checks_own_locks`
- Checks absolute targets with and without locks. `git_mid_rewrite_tests.rs::checks_own_locks`
- Checks relative targets under the working copy. `git_mid_rewrite_tests.rs::checks_own_locks`
- Accepts a target after a blank gitdir line. `git_mid_rewrite_tests.rs::checks_own_locks`
- Uses lossy pointer text. `git_mid_rewrite_tests.rs::checks_own_locks`
- Empty or invalid pointers never probe working copy locks. `git_mid_rewrite_tests.rs::checks_own_locks`
- A missing target answers false. `git_mid_rewrite_tests.rs::checks_own_locks`

## git_dirs
- A .git folder is both the own and common directory. `git_dirs_tests.rs::resolves_git_dirs`
- A link uses its admin directory and its common directory, defaulting to admin. `git_dirs_tests.rs::resolves_git_dirs`
- An absent .git fails with no .git of its own. `git_dirs_tests.rs::resolves_git_dirs`
- An unknown .git fails naming the entry. `git_dirs_tests.rs::resolves_git_dirs`

## ref_watch_paths
- Shared loose refs use the common directory. `ref_watch_paths_tests.rs::watches_ref`
- Missing loose refs select the nearest existing ancestor. `ref_watch_paths_tests.rs::watches_ref`
- Per-worktree refs use the own directory. `ref_watch_paths_tests.rs::watches_ref`
- Common packed-refs comes last only when present. `ref_watch_paths_tests.rs::watches_ref`

## git_head_watch_paths
- Absent .git fails with no .git of its own. `git_head_watch_paths_tests.rs::watches_head`
- Unknown .git fails naming it. `git_head_watch_paths_tests.rs::watches_head`
- Unreadable or invalid UTF-8 config fails naming it. `git_head_watch_paths_tests.rs::watches_head`
- Unknown storage fails naming the value. `git_head_watch_paths_tests.rs::watches_head`
- Missing config and explicit files storage use HEAD. `git_head_watch_paths_tests.rs::watches_head`
- Missing, invalid or escaping HEAD fails naming it. `git_head_watch_paths_tests.rs::watches_head`
- Detached HEAD is watched alone. `git_head_watch_paths_tests.rs::watches_head`
- A dangling loose link is watched without following it. `git_head_watch_paths_tests.rs::watches_head`
- A symbolic loose target is not read. `git_head_watch_paths_tests.rs::watches_head`
- A missing loose ref selects its nearest existing folder. `git_head_watch_paths_tests.rs::watches_head`
- Includes packed-refs last only when present for a branch. `git_head_watch_paths_tests.rs::watches_head`
- A separate admin directory doubles as common. `git_head_watch_paths_tests.rs::watches_head`
- Linked worktrees watch own HEAD and common branch refs. `git_head_watch_paths_tests.rs::watches_head`
- Worktree, bisect and rewritten refs use the own directory. `git_head_watch_paths_tests.rs::watches_head`
- Reftable watches own then common tables.list without duplicates. `git_head_watch_paths_tests.rs::watches_head`
- Missing tables.list fails naming it. `git_head_watch_paths_tests.rs::watches_head`

## git_is_sparse
- No own entry falls back to one bounded whole-index read. `git_is_sparse_tests.rs::reads_index_or_tags`
- Missing index answers false without git. `git_is_sparse_tests.rs::reads_index_or_tags`
- Version 2 answers false without git. `git_is_sparse_tests.rs::reads_index_or_tags`
- Version 3 skip-worktree answers true without git. `git_is_sparse_tests.rs::reads_index_or_tags`
- Linked version 4 uses the common config for SHA-256. `git_is_sparse_tests.rs::reads_index_or_tags`
- Unreadable index or commondir falls back to git. `git_is_sparse_tests.rs::reads_index_or_tags`
- Invalid commondir, unreadable config or unknown hash falls back to git. `git_is_sparse_tests.rs::reads_index_or_tags`
- Short, unsupported or split indexes fall back to git. `git_is_sparse_tests.rs::reads_index_or_tags`
- Only a NUL-delimited record tagged S answers true on fallback. `git_is_sparse_tests.rs::reads_index_or_tags`
- A failed fallback propagates the reply error. `git_is_sparse_tests.rs::reads_index_or_tags`

## git_sparse_leaves_out
- Rejects invalid paths before any file read. `git_sparse_leaves_out_tests.rs::reads_patterns`
- Requires an own git directory. `git_sparse_leaves_out_tests.rs::reads_patterns`
- Reads the linked worktree’s own patterns without config. `git_sparse_leaves_out_tests.rs::reads_patterns`
- Missing patterns answer false. `git_sparse_leaves_out_tests.rs::reads_patterns`
- Unreadable patterns fail naming the file. `git_sparse_leaves_out_tests.rs::reads_patterns`
- The last matching positive pattern keeps a path. `git_sparse_leaves_out_tests.rs::reads_patterns`
- The last matching negative pattern leaves a path out. `git_sparse_leaves_out_tests.rs::reads_patterns`
- A path’s own decision precedes its ancestors. `git_sparse_leaves_out_tests.rs::reads_patterns`
- The nearest decided folder wins. `git_sparse_leaves_out_tests.rs::reads_patterns`
- A trailing slash asks about a folder. `git_sparse_leaves_out_tests.rs::reads_patterns`
- Unmatched paths are left out. `git_sparse_leaves_out_tests.rs::reads_patterns`
- Unanchored patterns match at depth; slashed patterns start at the top. `git_sparse_leaves_out_tests.rs::reads_patterns`
- Cone and no-cone patterns use the same matcher. `git_sparse_leaves_out_tests.rs::reads_patterns`

## git_ignore_rule_files
- Asks for core.excludesFile with the bounded read configuration and policy. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- Lists the main or linked working copy’s own exclude before the home-expanded configured path. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- Without a local .git lists only the configured path. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- An unset key adds no path, with or without a local exclude. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- A failed configuration reply leaves the local exclude alone or fails without one. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- A runner error propagates even when a local exclude exists. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`

## git_ignore_rule_files_by_role
- Asks for core.excludesFile with the bounded read configuration and policy. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- Lists RepositoryExclude then ExcludesFile in a main working copy. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- Lists WorkingCopyExclude first in a linked copy and resolves the common exclude from commondir. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- An unreadable commondir supplies no RepositoryExclude. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- Without a local .git lists only ExcludesFile. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- A failed configuration reply leaves local excludes alone or fails without them. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- A runner error propagates even when a local exclude exists. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`

## git_is_ignored
- Runs bounded check-ignore -q on a relative path made absolute under the supplied folder. `src/ignore/git_is_ignored_tests.rs::check_path`
- An absolute path stays absolute. `src/ignore/git_is_ignored_tests.rs::check_path`
- Falls back to the joined path when absolute fails. `src/ignore/git_is_ignored_tests.rs::check_path`
- Exit zero means ignored and exit one means visible. `src/ignore/git_is_ignored_tests.rs::check_path`
- Other exits and runner failures return errors. `src/ignore/git_is_ignored_tests.rs::check_path`

## git_ignored_folders
- Asks ls-files for ignored entries with standard excludes, directory collapsing and NUL separators. `src/ignore/git_ignored_folders_tests.rs::listing`
- Retains both a collapsed folder and its listed children in git order. `src/ignore/git_ignored_folders_tests.rs::listing`
- The whole working directory is not an entry. `src/ignore/git_ignored_folders_tests.rs::listing`
- Git and runner failures propagate. `src/ignore/git_ignored_folders_tests.rs::listing`

## git_untracked_folders
- Asks ls-files for other entries with standard excludes, directory collapsing and NUL separators. `src/ignore/git_untracked_folders_tests.rs::listing`
- Keeps collapsed folders and loose files in git order. `src/ignore/git_untracked_folders_tests.rs::listing`
- The whole working directory is not an entry. `src/ignore/git_untracked_folders_tests.rs::listing`
- Git and runner failures propagate. `src/ignore/git_untracked_folders_tests.rs::listing`

## git_folder_ignored_files
- Uses subfolder rules for matching files relative to the root. `src/ignore/git_folder_ignored_files_tests.rs::local_rules`
- An empty folder returns no files. `src/ignore/git_folder_ignored_files_tests.rs::local_rules`

## git_folder_ignored_folders
- Uses subfolder rules and stops before reading a matching folder. `src/ignore/git_folder_ignored_folders_tests.rs::local_rules`
- An empty folder returns no folders. `src/ignore/git_folder_ignored_folders_tests.rs::local_rules`

## folder_entries
- Builds slash-separated relative paths for files and folders. `src/ignore/folder_entries_tests.rs::entries`
- Skips .git and both file and folder forms of .jj. `src/ignore/folder_entries_tests.rs::entries`
- Treats links as files without following them. `src/ignore/folder_entries_tests.rs::entries`
- Names an unreadable folder or missing entry in Failed. `src/ignore/folder_entries_tests.rs::entries`

## holds_git
- Recognizes a nested .git directory. `src/ignore/holds_git_tests.rs::nested_repository`
- Recognizes a linked worktree’s .git file. `src/ignore/holds_git_tests.rs::nested_repository`
- Recognizes a dangling .git link without following it. `src/ignore/holds_git_tests.rs::nested_repository`
- An absent .git does not stop descent. `src/ignore/holds_git_tests.rs::nested_repository`

## read_ignore_level
- Reads nested rules with the offset of their directory. `src/ignore/read_ignore_level_tests.rs::rules`
- Preserves an escaped leading hash as a literal pattern. `src/ignore/read_ignore_level_tests.rs::rules`
- Drops unescaped trailing spaces. `src/ignore/read_ignore_level_tests.rs::rules`
- A missing .gitignore supplies no rules. `src/ignore/read_ignore_level_tests.rs::rules`
- Other read failures name the .gitignore. `src/ignore/read_ignore_level_tests.rs::rules`

## walk_ignored_root
- Refuses a missing or non-folder root with Failed naming it. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Returns relative paths sorted by bytes. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Includes descendants of ignored folders in file mode. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Honors negation unless the parent is excluded. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Does not descend into nested repositories even under ignored folders. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Includes matching tracked files without reading the index. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Ignores rules outside the root and repository excludes. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Lists only the outermost excluded directory in folder mode. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Lists an ignored nested repository without descending into it. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`
- Lists matching links as files and excludes links and files from folder results. `src/ignore/walk_ignored_root_tests.rs::rooted_walk`


## TempIndex (make, env, path)
- The index path is `index` inside a fresh run folder. `temp_index_tests.rs::temp_index_uses_a_private_unsplit_index_and_drops_its_folder`
- Its env selects that index and turns split indexes off. `temp_index_tests.rs::temp_index_uses_a_private_unsplit_index_and_drops_its_folder`
- Dropping it removes its folder. `temp_index_tests.rs::temp_index_uses_a_private_unsplit_index_and_drops_its_folder`

## TempIndex::seeded
- One bounded rev-parse --git-path index with GIT_READ_CONFIG, GIT_ENV_STORED then the caller's env. `temp_index_seeded_tests.rs::seeded_copies_the_index_named_by_git`
- Copies the index from the path git answered. `temp_index_seeded_tests.rs::seeded_copies_the_index_named_by_git`
- A working copy with no index file gives an empty copy. `temp_index_seeded_tests.rs::seeded_copies_the_index_named_by_git`
- Any other copy error is Failed naming both paths. `temp_index_seeded_tests.rs::seeded_copies_the_index_named_by_git`
- A git refusal is reply_utf8_line's error, its exit code kept. `temp_index_seeded_tests.rs::seeded_copies_the_index_named_by_git`

## reply_tree_id
- One full SHA-1 or SHA-256 id line is the tree. `reply_tree_id_tests.rs::reply_tree_id_answers_one_full_id_line`
- Any other line is Failed naming it; a git failure keeps its words and exit code. `reply_tree_id_tests.rs::reply_tree_id_answers_one_full_id_line`

## is_partial_copy
- Reads core.sparseCheckout as a boolean with the caller's config, env and limit. `is_partial_copy_tests.rs::is_partial_copy_reads_the_sparse_setting`
- "true" is partial; false or exit 1 (not set) is not. `is_partial_copy_tests.rs::is_partial_copy_reads_the_sparse_setting`
- Any other exit, and Unavailable, is reply_error's error. `is_partial_copy_tests.rs::is_partial_copy_reads_the_sparse_setting`

## mark_outside_cone
- Lists the index entries and feeds them unchanged to sparse-checkout check-rules. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- Marks only the entries outside the cone, and runs no update when there are none. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- Under Bounded the update runs BoundedWrite; any other limit is kept. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- With only_absent, presence is read without following links; files, folders and links on disk are kept. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- A missing path and a path beneath a regular file are absent. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`

## git_record_nested_repository
- A revision that is not an object id is refused before any run, the empty path too. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`
- An empty path is refused before any run. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`
- Index lock paths, then the unlimited update-index with one literal --cacheinfo argument, GIT_ENV_STORED and no stdin, wrapped by locks_left_after. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`
- Ok; a failed start, a non-zero exit, NotAWorkingCopy and Unavailable answered as git's reply reads. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`

## git_track_paths_with_kinds
- No paths is Ok with no run. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- A path holding NUL, then a Folder kind, is refused before any run. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- The index lock paths wrap only the literal forced add and the index write. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- Names NUL-joined on stdin; the prefix read bounded; the listing and the write unlimited; GIT_ENV_STORED on every run and GIT_READ_CONFIG on the reads. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- Each path written with the listing's object, the prefix and its kind's mode, in the caller's order. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- A malformed listing, a path missing from it and a gitlink/kind mismatch either way stop before the index write. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- Ok, Unavailable and git's refusal at each run. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`

## git_stage_all
- Index lock paths, then the unlimited add -A -- . with hooks off, GIT_ENV_STORED and no stdin, wrapped by locks_left_after. `git_stage_all_tests.rs::git_stage_all_requests_and_answers`
- Ok; a failed start, a non-zero exit, NotAWorkingCopy (exit 128, not a git repository) and Unavailable. `git_stage_all_tests.rs::git_stage_all_requests_and_answers`

## git_commit_index
- An empty name or email, a line break or NUL in either, and NUL in the message are refused before any run. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- An unarmed call reads no branch and locks HEAD and the index. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- An armed call reads the branch (bounded symbolic-ref) and locks it too; a detached HEAD (exit 1) locks HEAD alone. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- A refused, Unavailable, empty or non-UTF-8 branch read stops before the commit. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- Only the commit is wrapped by locks_left_after: unlimited, unsigned, no hooks, empty allowed, the identity set and the dates removed. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- A failed start or wait, Unavailable, exit 128 outside a repository (NotAWorkingCopy) and a non-zero exit with stdout, stderr, args and status. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`

## git_move_refs
- No moves is Moved with no label check and no run. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- A refused label comes before the input checks. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- Names not full, forbidden bytes, duplicates, bad old or new ids and an impossible delete are refused with no run. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- Every moved ref's lock paths, no index; one unlimited transaction wrapped by locks_left_after, with create, update and delete lines on stdin. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- GIT_ENV_STORED, with and without the label's pair. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- Ok is Moved; an unknown exit, a signal, NotAWorkingCopy and Unavailable answer with no read-back. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`

## git_put_on_branch
- A refused label comes before the branch checks, with no run. `git_put_on_branch_tests.rs::git_put_on_branch_refuses_before_any_run`
- A branch not starting with refs/, or holding NUL, LF or CR, is refused with no run. `git_put_on_branch_tests.rs::git_put_on_branch_refuses_before_any_run`

## git_commit_tree
- A tree or parent that is not a full id is refused before git runs. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- A refused author or committer name, email or date is refused before git runs. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- A message holding NUL is refused before git runs. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- Parents in order, --no-gpg-sign, the exact message on stdin, bounded, GIT_ENV_STORED. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- A given and an absent identity each handled on its own, a root commit included. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- One full commit id is the answer; an empty or malformed one is Failed. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- Git's exit code, a failed start and Unavailable kept. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`

## git_commit_tree_signed_if_configured
- Question 54's refusals come before the configuration read. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- The commit.gpgsign read is bounded, with the read config and env. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- Unset or false commits unsigned. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- A value git cannot read as a boolean, a malformed record or an Unavailable read writes nothing. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- A failed unsigned commit stops before signing. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- True signs after the unsigned commit, with the same identities, parents and message. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- A signed success answers the signed id; a malformed signed id is Failed. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- A signing exit is SigningFailed with git's stderr untrimmed. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`
- A signal is Failed carrying it; the signing limit is Unavailable. `git_commit_tree_signed_if_configured_tests.rs::signed_tree_requests_and_answers`

## git_write_blob
- The bytes exactly, NUL and CR LF included, on stdin with --no-filters, bounded, GIT_ENV_STORED. `git_write_blob_tests.rs::write_blob_requests_and_answers`
- Empty bytes are accepted. `git_write_blob_tests.rs::write_blob_requests_and_answers`
- One full 40- or 64-digit id is the answer; a malformed or empty answer is Failed. `git_write_blob_tests.rs::write_blob_requests_and_answers`
- Git's exit code, a failed start and Unavailable kept. `git_write_blob_tests.rs::write_blob_requests_and_answers`

## git_merge_trees
- ours, theirs, a given base or attributes_from that is not a full id is refused before git runs. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- --attr-source and the optional --merge-base in one bounded run with GIT_ENV_STORED. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- A clean merge answers the tree. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- A conflict answers the tree and the conflicted paths in order, informational fields ignored. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- A missing tree, missing conflict paths, an unterminated path and non-UTF-8 output are Failed. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- An exit with no tree, git's refusal, a failed start and Unavailable kept. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`

## git_replay_onto
- base, onto or attributes_from that is not a full id is refused before git runs. `git_replay_onto_tests.rs::git_replay_onto_requests_and_answers`
- A tip ref not full, starting with a dash, or holding NUL or a line break is refused before git runs. `git_replay_onto_tests.rs::git_replay_onto_requests_and_answers`
- A git with no replay command is Failed with no replay run. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- --attr-source, the range, --onto and --ref-action=print when supported, in one unlimited run with GIT_ENV_STORED. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- Update lines become expected-old/new moves; no output is no moves. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- A silent exit 1 is a conflict; exit 1 with output and other exits keep the failure. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- A malformed update, short ids, no final line feed and non-UTF-8 output are Failed. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- A failed start and Unavailable kept. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`

## git_pack_store
- Only packed-refs' lock asked, and it wraps the maintenance run. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- A lock-paths failure stops before maintenance. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- maintenance run --task=gc, unlimited, GIT_ENV_STORED, no --auto. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- Exit 0 is Ok, a quiet skip included. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- Git's exit code, a failed start and Unavailable kept. `git_pack_store_tests.rs::pack_store_requests_and_answers`

## git_files_as_tree
- A base that is not a full id and an unusable exclude are refused before any run or file call. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- Windows backslash excludes are refused before any write. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- Only an empty prefix or one line feed is the working copy's top. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- The base read into a private index with literal pathspecs. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- A partial copy marks the entries outside its cone before the add; broken sparse rules are Failed. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- Folder and exact-path excludes applied in the unlimited sparse add, without literal-pathspec mode. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- write-tree (BoundedWrite) answers the tree id; the temp folder is removed on success and on failure. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`

## git_index_as_tree
- Copies the index git names; no index gives the empty tree. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- write-tree on the private unsplit index, its full id read. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- An exit with a code lists the unmerged paths from the working copy's top, once each in first-seen order. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- A malformed unmerged record is its parse failure. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- An empty or failed listing keeps write-tree's own failure. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- A signal, Unavailable, a failed wait and a malformed tree id read no unmerged paths. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- The temp folder is removed on success and on failure. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`

## git_tree_with_paths
- base or from that is not a full id is refused before any run or file call. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- Unusable, NotAsStored and Overlap paths are Refused before any run or file call. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- The ls-tree reads are literal and non-recursive, leading dashes and pattern characters included. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- The first folder in from, in path order, is FolderInFrom. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- Only the paths from lacks are read from base; a folder there is FolderInBase. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- Present entries set their mode and id; missing ones get the zero-id remove line. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- No paths reads nothing and writes base's tree. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- An index-write conflict keeps git's failure; Unavailable, a failed start and a malformed id pass on. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`
- The temp folder is removed on success and on failure. `git_tree_with_paths_tests.rs::git_tree_with_paths_requests_and_answers`

## git_tree_of_entries
- Bad paths, duplicates and overlapping entries either way are refused before any run or file call. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- Folder kinds and bad ids are refused before any run or file call. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- File, executable, link and nested-repository entries go on stdin with their exact modes and literal paths. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- No entries skips update-index and answers the empty tree. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- A missing blob keeps git's exit and words; Unavailable and a failed start pass on. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- Runs use the private unsplit index, whose folder is removed on success and on failure. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`

## git_lineage
- Detached HEAD without trunk gives one unnamed layer at depth zero with no base or changes. `src/refs/git_lineage_tests.rs::reads_inferred_layers`
- Reads HEAD before config and local refs, comparing adjacent tips origin first. `src/refs/git_lineage_tests.rs::reads_inferred_layers`
- Stops after status outside a repository. `src/refs/git_lineage_tests.rs::reads_inferred_layers`

## git_lineage_config
- Uses one bounded config query with the lineage key pattern. `src/refs/git_lineage_config_tests.rs::reads_config`
- Treats silent exit 1 as no settings. `src/refs/git_lineage_config_tests.rs::reads_config`
- Propagates config errors including exit 1 with stderr. `src/refs/git_lineage_config_tests.rs::reads_config`

## lineage_folder
- Accepts a folder and rejects a missing path or file as NotAWorkingCopy. `src/refs/lineage_folder_tests.rs::requires_folder`

## git_lineage_checked_out
- Rejects a missing path or file before git and maps a non-repository folder to no checkout. `src/refs/git_lineage_checked_out_tests.rs::reads_checkout`
- Keeps the short branch without a commit when unborn and the commit without a branch when detached. `src/refs/git_lineage_checked_out_tests.rs::reads_checkout`

## lineage_watch_root
- Preserves a root with its own .git without running git and asks for the top level otherwise. `src/refs/lineage_watch_root_tests.rs::resolves_watch_root`

## git_lineage_head
- Refuses a missing directory or a file without git, through git_lineage_checked_out. `src/refs/git_lineage_checked_out_tests.rs::reads_checkout`
- Returns a short branch or detached tip. `src/refs/git_lineage_head_tests.rs::reads_head`
- Distinguishes outside a repository from unborn HEAD. `src/refs/git_lineage_head_tests.rs::reads_head`

## git_lineage_chain
- Tries missing parent then local upstream then trunk nearest first. `src/refs/git_lineage_chain_tests.rs::reads_candidates`
- Stops at the first repeated branch including own. `src/refs/git_lineage_chain_tests.rs::reads_candidates`

## layer_above_candidates
- Orders parent, local upstream and trunk for an exact dotted branch name. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes the current branch as a trunk fallback. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Returns only the trunk for detached HEAD. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Returns no candidates without settings. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes upstreams with a nonlocal remote. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes merges outside refs/heads/. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Excludes upstreams missing either key. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Skips empty names. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Keeps only the first occurrence of a candidate. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`
- Uses the last setting for each branch key. `src/refs/layer_above_candidates_tests.rs::lineage_candidates_follow_precedence`

## git_layers
- Checks both full ids before running git. `src/refs/git_layers_tests.rs::compares_tips`
- Diffs tips even without a merge base and reads raw blobs. `src/refs/git_layers_tests.rs::compares_tips`

## git_lineage_along
- Refuses an empty, option or NUL name before the folder check, then a file or missing folder before checking branch names. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Fails for unborn HEAD. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Rejects empty, option and NUL names before any run. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Checks all names before reading HEAD. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Resolves local commits without config and compares to HEAD. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Preserves failed lookup status and first stderr line. `src/refs/git_lineage_along_tests.rs::reads_named_layers`

## git_lineage_watch_paths
- Watches HEAD and the nearest existing branch folder for unborn HEAD. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Uses the working copy root for a subfolder. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Includes every layer’s parent, local upstream and trunk in order, using the nearest existing folder for missing refs and listing packed-refs once. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Lists HEAD watches then configs then candidate watches with packed refs and trunk deduplicated. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Uses only table lists and configs for reftable. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Returns no watches outside a repository. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`

## git_nested_repository_pins
- Reads the whole staged index with the bounded read configuration and environment, returning parsed gitlink paths and revisions. `working_copy/git_nested_repository_pins_tests.rs::nested_pins_reads_the_whole_index`
- Converts a git refusal through reply_bytes instead of returning an empty listing. `working_copy/git_nested_repository_pins_tests.rs::nested_pins_reads_the_whole_index`

## PrivateIndex::beside
- Checks the suffixed name without following links and skips a used name before returning an unused sibling. `index/private_index_tests.rs::beside_skips_a_used_suffixed_name`

## PrivateIndex drop
- Removes the private index and its lock. `index/private_index_tests.rs::drop_removes_private_index_and_lock`

## git_fill_through_own_index
- Resolves the index absolutely and sends read-tree then checkout-index without a time limit, with stored objects and a private unsplit index. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- Leaves another git's index lock untouched and names it in the refusal. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- Removes its own lock after a failed rename and reports the installation failure. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- A refused checkout leaves no installed index and removes the private file and lock. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- Installs the checked-out revision's index after writing every file. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_fills_a_copy_without_an_index`
- Installs the index correctly when the working-copy directory is relative. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_fills_a_copy_without_an_index_from_a_relative_dir`
- A stopped fill leaves no installed index or held working-copy locks, and a retry writes every file. `tests/vcs/git_vcs_under_locks.rs::sparse_off_repeat_after_stopped_fill_writes_every_file`

## git_sparse_off
- A missing index starts the private fill before disable and an installation failure stops the operation. `sparse/git_sparse_off_tests.rs::sparse_off_fills_before_disabling_and_stops_on_install_failure`
- Restores excluded files, clears skip-worktree entries and disables cone checkout. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_cone`
- Restores the whole copy when called from a subfolder. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_cone_from_subfolder`
- Restores excluded files and disables non-cone checkout. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_no_cone`
- Preserves local edits, deletions and untracked files. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_keeps_local_changes`
- Preserves an untracked file occupying an excluded path. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_keeps_untracked_file_at_left_out_path`
- Leaves a whole copy's files, index and configuration unchanged. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_leaves_a_whole_copy_unchanged`
- Fills a newly made copy without an index and turns sparse checkout off. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_fills_a_copy_without_an_index`
- Changes only the requested linked working copy. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_changes_only_the_linked_copy`
- Repeating a completed operation leaves the result unchanged. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_second_call_leaves_the_result_unchanged`
- Finishes an interrupted sparse disable. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_finishes_a_stopped_run`
- Names the index and configuration locks of a stopped linked-worktree operation. `tests/vcs/git_vcs_under_locks.rs::sparse_off_names_index_and_config_locks_linked_worktree`
- Retries a stopped private fill from an absent index and writes every file. `tests/vcs/git_vcs_under_locks.rs::sparse_off_repeat_after_stopped_fill_writes_every_file`

## git_set_index
- Preserves sparse state and working files when replacing the index. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`
- Resets a partial copy's index while preserving an unstaged edit and its cone. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_reset_preserves_unstaged_edit_and_cone`
- Marks only absent outside-cone entries, preserving present files and their bytes from the top or a subfolder, including a sparse index. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_marks_only_absent_entries_outside_the_cone`
- Treats an outside-cone entry beneath a regular file as absent without changing the obstructing file. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_marks_an_entry_under_a_file_outside_the_cone`

## git_put_on_branch
- An absent ref fails before locking or moving HEAD. `git_put_on_branch_tests.rs::git_put_on_branch_requests_and_answers`
- An existing ref is attached with a labelled symbolic-ref run under HEAD locks only. `git_put_on_branch_tests.rs::git_put_on_branch_requests_and_answers`
- A refused symbolic-ref returns git's failure. `git_put_on_branch_tests.rs::git_put_on_branch_requests_and_answers`

## git_move_refs
- A refused transaction reads refs in order and returns Stale at the first unexpected value. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- When every ref still holds its expected value, the transaction returns git's failure rather than Stale. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`

## git_commit_index
- A successful commit reads HEAD back with a bounded rev-parse and returns the new revision. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`

## git_commit_with_hooks
- Commits the hooked tree and message unsigned and returns the new commit and message. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_outcomes`
- A pre-commit refusal returns the hook, exit and combined output without running commit-msg or committing. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_outcomes`

## git_commit_with_hooks_signed_if_configured
- Reads signing configuration before hooks and returns the unsigned commit when signing is disabled. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_outcomes`
- When signing is enabled, signs the hooked tree and message and returns the signed commit. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_outcomes`
- A pre-commit refusal prevents both committing and signing. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_outcomes`
- A signer refusal after passing hooks returns SigningFailed with the signer output. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_outcomes`
