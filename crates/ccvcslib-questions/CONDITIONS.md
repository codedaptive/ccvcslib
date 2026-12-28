# ccvcslib-questions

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
- Class 3 (contract: GitVcs reaches q19): Checks out only the revision, detached, sharing the source's objects. `tests/vcs/git_vcs_working_copy_at.rs::make_working_copy_at_checks_out_only_the_revision_and_shares_objects`

## git_copy_repository_at
- Refuses a non-revision id before git runs. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Refuses an empty, parentless or non-UTF-8 destination before git runs. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Refuses an existing destination, including a dangling link, without changing it or running git. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Reads the source top level with a bounded run, then clones quietly with file protocol allowed, --no-checkout and --no-hardlinks in the destination's parent without a time limit. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Checks out the requested revision detached in the destination with autocrlf and detached-head advice disabled, without a time limit. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- Stops at the first refused read, clone or checkout and returns Failed with git's words and exit status. `working_copy/git_copy_repository_at_tests.rs::independent_copy`
- class 3 (contract: GitVcs reaches q25): checks out an independent detached copy and refuses a folder that is not empty. `tests/vcs/git_vcs_runner_writes.rs::copy_repository_at_checks_out_an_independent_detached_revision`

## git_make_repository
- Runs quiet init with hooks disabled, the stored environment and no time limit. `working_copy/git_make_repository_tests.rs::init`
- Requests only the config lock for an armed call on a folder holding .git and watches the returned locks around init. `working_copy/git_make_repository_tests.rs::init`
- Skips lock discovery when unarmed or fresh and still runs init when lock discovery fails. `working_copy/git_make_repository_tests.rs::init`
- Returns NotAWorkingCopy for a missing folder and Failed with git's words and exit status for a refusal. `working_copy/git_make_repository_tests.rs::init`
- class 3 (contract: GitVcs reaches q22): initializes the existing folder. `tests/vcs/git_vcs_runner_writes.rs::make_repository_initializes_the_existing_folder`
- class 1 (section 5, rule 2): a hooks path in the user's global configuration runs no hook. `tests/global_hooks.rs::a_global_hooks_path_runs_no_hook_in_make_repository_stage_all_or_commit_index`

## git_make_empty_working_copy
- Refuses a revision that is not a full object id before running git. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Refuses a short ref, non-branch ref, empty branch name or option-like branch name before running git. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Refuses an empty or non-UTF-8 destination, an existing destination including a dangling link, or a missing parent before running git. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Checks the destination without following links and its parent as a followed folder. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Requests the new worktree HEAD lock and, for a branch, the branch lock, and watches the returned locks around creation. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Runs worktree add --no-checkout detached or with -b and the short branch name, with the stored environment and no time limit. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Returns Failed with git's words and exit status on refusal. `working_copy/git_make_empty_working_copy_tests.rs::empty_copy`
- Class 3 (contract: GitVcs reaches q64): Makes a branch or detached copy with no files and refuses bad requests. `tests/vcs/git_vcs_working_copy_writes.rs::make_empty_working_copy_creates_branch_or_detached_and_refuses_bad_requests`

## git_remove_working_copy
- Refuses an empty or non-UTF-8 copy path before running git. `working_copy/git_remove_working_copy_tests.rs::remove`
- Makes the copy path absolute and passes it after -- to worktree remove with the stored environment and no time limit. `working_copy/git_remove_working_copy_tests.rs::remove`
- Supplies --force only when even_with_changes is true. `working_copy/git_remove_working_copy_tests.rs::remove`
- Returns Failed with git's words and exit status when removal is refused. `working_copy/git_remove_working_copy_tests.rs::remove`
- Class 3 (contract: GitVcs reaches q67): Removes a copy, refusing untracked files unless forced. `tests/vcs/git_vcs_working_copy_writes.rs::remove_working_copy_requires_force_for_untracked_files`

## git_check_tree
- Rejects a short revision before any run. `changes/git_check_tree_tests.rs::working_copy_run_tree_check`
- Checks the stored object type with unlimited cat-file, accepts a tree, refuses a commit and translates git refusal. `changes/git_check_tree_tests.rs::working_copy_run_tree_check`

## git_set_index_file
- Rejects empty and short revisions before any run and non-tree objects before reset. `changes/git_check_tree_tests.rs::working_copy_run_tree_check`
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
- Runs every read, the lock and the restore from a folder below the top, with the paths as given. `changes/git_write_paths_from_tests.rs::working_copy_run_restore`
- A refused prefetch stops before the lock and the restore. `changes/git_write_paths_from_tests.rs::working_copy_run_restore`
- A refused fetch answers Failed with git's stderr and writes nothing: no restore runs. `changes/git_write_paths_from_tests.rs::working_copy_run_restore`
- Class 3 (contract: GitVcs reaches q63): Writes literal paths and refuses missing ones. `tests/vcs/git_vcs_working_copy_writes.rs::write_paths_from_writes_literal_paths_and_refuses_missing_paths`
- Class 1 (spec section 5, question 63, checked on git 2.56: paths starting with -): Writes leading-dash paths. `tests/vcs/git_vcs_working_copy_writes.rs::write_paths_from_writes_leading_dash_paths`
- Class 1 (git's behaviour on disk, designer #2937; section 5 q63): Fetches a missing blob. `tests/vcs/git_vcs_working_copy_writes.rs::write_paths_from_fetches_missing_blob`
- Class 1 (git's behaviour on disk, designer #2937; section 5 q63): Keeps files the tree lacks under a named folder. `tests/vcs/git_vcs_working_copy_writes.rs::write_paths_from_folder_preserves_files_the_tree_lacks`
- class 1 (section 11): a stop while git holds index.lock names no lock once git has removed it. `tests/vcs/git_vcs_under_locks.rs::write_paths_from_releases_index_lock`

## prefetch_missing_blobs
- Lists recursively and batch-checks blob ids with lazy fetch disabled, stopping for no blobs or no missing blobs. `reads/prefetch_missing_blobs_tests.rs::working_copy_run_prefetch`
- Skips absent or disabled promisors, refuses unusable remote names and propagates config errors other than exit one. `reads/prefetch_missing_blobs_tests.rs::working_copy_run_prefetch`
- Fetches only missing ids on stdin under the shallow lock with the caller environment and propagates refusal. `reads/prefetch_missing_blobs_tests.rs::working_copy_run_prefetch`
- A fetch git refuses answers Failed with git's stderr and exit status. `reads/prefetch_missing_blobs_tests.rs::working_copy_run_prefetch`

## git_move_working_copy
- Rejects invalid source before any run and invalid target after the source tree check. `working_copy/git_move_working_copy_tests.rs::working_copy_run_move`
- Refreshes under the index lock, dry-runs without locks and moves under the index lock only after a successful check. `working_copy/git_move_working_copy_tests.rs::working_copy_run_move`
- Reports all blockers after a recognized dry-run or write refusal and translates other failures. `working_copy/git_move_working_copy_tests.rs::working_copy_run_move`
- Class 3 (contract: GitVcs reaches q62): Moves, or reports every blocker with nothing changed. `tests/vcs/git_vcs_working_copy_writes.rs::move_working_copy_moves_or_reports_every_blocker`
- Class 1 (spec section 5, question 62, checked on git 2.56: untracked file in and outside the cone): Refuses an untracked file at an added path. `tests/vcs/git_vcs_working_copy_writes.rs::move_working_copy_refuses_untracked_in_and_outside_cone`
- Class 1 (spec section 5, question 62, checked on git 2.56: a tracked file only touched): Moves after refreshing a touched file. `tests/vcs/git_vcs_working_copy_writes.rs::move_working_copy_refreshes_a_touched_tracked_file`
- Class 1 (spec section 5, question 62, checked on git 2.56: an ignored file at an added path): Writes over an ignored file. `tests/vcs/git_vcs_working_copy_writes.rs::move_working_copy_overwrites_an_ignored_file`
- class 1 (section 24, on the git 2.46.0 floor build only): a file that already holds the target moves on git 2.46.0. `tests/vcs/git_vcs_floor.rs::floor_move_working_copy_dry_run`

## git_move_refusal_paths
- Reads changed, staged and tagged working-copy paths in order with the stored environment and propagates refusal. `working_copy/git_move_refusal_paths_tests.rs::working_copy_run_blockers`
- Includes the named blocker and overlapping local changes, excludes deleted files and returns sorted paths. `working_copy/git_move_refusal_paths_tests.rs::working_copy_run_blockers`

## git_fill_working_copy
- Resets the index without sparse checkout and checks out all entries ignoring skip-worktree bits, both under the index lock. `working_copy/git_fill_working_copy_tests.rs::working_copy_run_fill`
- Propagates either refusal and skips checkout when reset fails. `working_copy/git_fill_working_copy_tests.rs::working_copy_run_fill`
- Class 3 (contract: GitVcs reaches q65): Writes every file, after choosing paths too, with fresh stat data. `tests/vcs/git_vcs_working_copy_writes.rs::fill_working_copy_writes_every_file_even_after_choosing_paths`
- Requests the index lock and notes it around both read-tree and checkout-index. `working_copy/git_fill_working_copy_tests.rs::working_copy_run_fill`

## git_choose_paths
- Refuses unusable cone paths before any run or file access. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Requests the index lock only and wraps the set and fill writes with it. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Sends sparse-checkout set --cone -- with the supplied paths, literal pathspecs first, stored environment and unlimited limit. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Reads the index path with rev-parse and checks its existence relative to the working copy. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Returns success without read-tree when the index exists. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Runs read-tree -m -u HEAD when the index is absent. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Returns git's refusal without reading the index. `sparse/git_choose_paths_tests.rs::git_choose_paths_requests`
- Class 3 (contract: GitVcs reaches q66 choose_paths): Sets cones from empty and populated indexes. `tests/vcs/git_vcs_working_copy_writes.rs::choose_paths_sets_cones_from_empty_and_populated_indexes`

## git_add_paths
- Refuses unusable cone paths before any run. `sparse/git_add_paths_tests.rs::git_add_paths_requests`
- Requests the index lock only and wraps the add write with it. `sparse/git_add_paths_tests.rs::git_add_paths_requests`
- Sends sparse-checkout add -- with the supplied paths, literal pathspecs first, stored environment and unlimited limit. `sparse/git_add_paths_tests.rs::git_add_paths_requests`
- Returns git's refusal with its exit status. `sparse/git_add_paths_tests.rs::git_add_paths_requests`
- Class 3 (contract: GitVcs reaches q66 add_paths): Extends a cone and refuses invalid paths or a full copy. `tests/vcs/git_vcs_working_copy_writes.rs::add_paths_extends_a_cone_and_refuses_invalid_or_full_copy`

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
- class 3 (contract: GitVcs reaches q49): lists the refs matching each pattern, an annotated tag unpeeled. `tests/vcs/git_vcs_remotes.rs::remote_refs_lists_the_refs_matching_the_patterns_tags_unpeeled`
- class 1 (section 25): URL credentials are masked in the failure's args, Display and Debug. `tests/vcs/git_vcs_failure_signal.rs::remote_refs_masks_url_credentials_in_failure`

## git_remote_push_urls
- Refuses empty, dash-led and NUL-containing remotes before any run. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- Requests all push URLs in one bounded configuration read without lazy fetching. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- Returns resolved URLs in git order. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- Keeps the remote name when git reports it instead of a URL. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- An unknown remote fails with exit 2. `remotes/git_remote_push_urls_tests.rs::git_remote_push_urls_contract`
- class 1 (section 3, question 49, checked on git: "in git's order: its pushurl entries when set, else its url entries"): the url, the push urls in their configured order, or the remote's own name. `tests/vcs/git_vcs_remotes.rs::remote_push_urls_answers_the_url_the_push_urls_in_order_or_the_remotes_own_name`

## git_fetch_ref
- Refuses empty, dash-led and NUL-containing remotes before lock discovery. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Refuses incomplete source or destination names before lock discovery. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Requests destination and shallow locks and monitors them around the fetch. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Forces only the requested ref without a time limit and answers Fetched. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- The missing remote ref answers MissingSource without another write. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- Exit 128 whose stderr has a warning line before the exact `fatal: couldn't find remote ref <remote_ref>` line still answers MissingSource. `remotes/classify_fetch_ref_tests.rs::classify_fetch_ref_reads_missing_source_from_git_refusal_line`
- Other exit 128 failures keep git's error. `remotes/git_fetch_ref_tests.rs::git_fetch_ref_contract`
- class 3 (contract: GitVcs reaches q68): forces one ref with no other write; MissingSource and git's 128 refusals. `tests/vcs/git_vcs_remote_writes.rs::fetch_ref_forces_one_ref_without_other_writes_and_reports_failures`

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
- class 3 (contract: GitVcs reaches q69): outcomes in order and the tracking refs moved. `tests/vcs/git_vcs_remote_writes.rs::push_refs_reports_ordered_outcomes_and_updates_tracking_refs`
- class 3 (contract: GitVcs reaches q69a): all refs or none change. `tests/vcs/git_vcs_remote_writes.rs::push_refs_atomic_reports_outcomes_and_changes_all_or_no_refs`
- class 1 (section 8, checked on git: "the label reaches ... the pre-push hook of a push"): the label reaches the pre-push hook git runs. `tests/vcs/git_vcs_remote_writes.rs::push_refs_passes_label_to_pre_push_hook`
- class 1 (section 8, checked on git: "the label reaches ... the pre-push hook of a push"): the pre-push hook git runs for an atomic push reads the allowed label, and with no label reads none. `tests/vcs/git_vcs_remote_writes.rs::push_refs_atomic_follows_the_label_rules`
- Refuses a label rule 73 does not allow before git runs. `remotes/git_push_refs_tests.rs::git_push_refs_contract`
- class 1 (section 36): question 69b answers the remote hooks' output as messages, credentials masked. `tests/vcs/git_vcs_push_messages.rs::push_refs_with_messages_reports_remote_output`
- class 1 (section 36): question 69c answers a pre-receive decline with its messages. `tests/vcs/git_vcs_push_messages.rs::push_refs_atomic_with_messages_reports_pre_receive_decline`
- class 1 (section 36): a remote reference-transaction guard fails 69, 69a, 69b and 69c with 128 and moves nothing. `tests/vcs/git_vcs_push_messages.rs::push_refs_family_reports_reference_transaction_failure`
- class 1 (section 14, question 69a, checked on git 2.56): a remote with receive.advertiseAtomic false fails the atomic push with git's 128 and its message, and nothing is pushed. `tests/vcs/git_vcs_remote_writes.rs::push_refs_atomic_fails_when_remote_does_not_advertise_atomic`
- class 1 (section 5, question 69, checked on git: "a local pre-push hook ... is Failed with git's stderr"): a push a local pre-push hook refuses is Failed with git's stderr, and nothing is pushed. `tests/vcs/git_vcs_remote_writes.rs::push_refs_reports_local_hook_error`

## git_hooks_folder
- Requests the absolute hooks path then core.hooksPath with bounded read settings. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Returns the folder from git's answer line. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Exit 0 strips only one final LF from the setting. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- A configured empty value stays present. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Exit 1 means unset. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Other exits keep git's error and status. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- Rejects a non-UTF-8 setting. `commits/git_hooks_folder_tests.rs::git_hooks_folder_contract`
- On git, class 3 (contract: GitVcs reaches q47): reports the shared default or resolves core.hooksPath while retaining its configured value. `tests/vcs/git_vcs_tree_and_misc_reads.rs::hooks_folder`

## git_commit_with_hooks
- Refuses a short tree id before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses a short parent id before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses an invalid author before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses an invalid committer before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Refuses a NUL in the message before any run. `commits/git_commit_with_hooks_tests.rs::git_commit_with_hooks_refuses_before_any_run`
- Class 1 (section 9, checked on git): Returns the hook refusal without committing. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Class 1 (section 9, checked on git): Commits with the message commit-msg left. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_uses_edited_message_byte_for_byte`
- Class 1 (section 9, checked on git): Honors a relative hooks path and skips missing or nonexecutable hooks. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_respects_relative_hooks_path_and_skips_missing_or_nonexecutable_hooks`
- Class 1 (section 9, checked on git): Hooks in a partial copy leave files outside the cone and the working index unchanged. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_partial_copy_keeps_outside_cone_entries`
- Class 1 (section 9, checked on git): The private index marks only absent entries outside the cone as skip-worktree. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_private_index_marks_only_absent_entries_outside_the_cone`
- Class 1 (section 9, checked on git): Hooks keep the caller's locale but use a private index with prompts disabled. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_preserves_caller_locale_and_scrubs_hook_environment`
- On git, class 1 (spec 24): the pre-commit hook sees the replacement commit message. `tests/vcs/git_vcs_stored_history.rs::commit_with_hooks_sees_replacement`

## git_commit_with_hooks_signed_if_configured
- Refuses a short tree id before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses a short parent id before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses an invalid author before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses an invalid committer before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Refuses a NUL in the message before reading configuration. `commits/git_commit_with_hooks_signed_if_configured_tests.rs::git_commit_with_hooks_signed_if_configured_refuses_before_any_run`
- Class 1 (section 27, checked on git): Invalid signing configuration fails before hooks. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_bad_boolean`
- Class 1 (section 27, checked on git): Signs the hooked tree and message when enabled. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_signed`
- Class 1 (section 27, checked on git): A refusal prevents signing. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_refused`
- Class 1 (section 27, checked on git): Reports a signer failure after hooks pass. `tests/vcs/git_vcs_signed_commits.rs::commit_with_hooks_signer_fails`

## commit_with_hooks_run
- Creates separate temporary folders for the index and message, writes the supplied message and removes both folders on return. `commits/commit_with_hooks_run_tests.rs::hooks_use_private_index_and_message_folders`
- Reports the refusing hook and its exit code. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Includes stdout then stderr as lossy text on refusal. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Class 1 (section 9, checked on git): Reports signal termination in the refusal output. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Class 1 (section 9, checked on git): Skips commit-msg when pre-commit refuses. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Class 1 (section 9, checked on git): Leaves the working index unchanged. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Class 1 (section 9, checked on git): Removes the private message file. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_outcomes_preserve_working_copy_and_remove_temporary_files`
- Preserves edits and trailing newlines from commit-msg. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`
- Class 1 (section 9, checked on git): Starts hooks with the supplied tree. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Class 1 (section 9, checked on git): Includes changes staged by pre-commit. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Class 1 (section 9, checked on git): Excludes unstaged edits. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Class 1 (section 9, checked on git): Reports unmerged entries instead of creating a commit. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_gives_hooks_the_given_tree_and_commits_what_pre_commit_stages`
- Class 1 (section 9, checked on git): Does not trigger post-index-change during private index writes. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_does_not_run_post_index_change`
- Class 1 (section 9, checked on git): Runs hooks in the bare repository directory. `tests/vcs/git_vcs_commit_writes.rs::commit_with_hooks_runs_hooks_in_bare_repository`
- Sends the hook request with only the index pairs. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Exit 0 permits the next step. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- No exit code fails with arguments and signal. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Propagates runner errors. `commits/commit_hook_refusal_tests.rs::commit_hook_refusal_contract`
- Reports a message read failure. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`
- Rejects a non-UTF-8 hooked message. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`
- Rejects NUL in the hooked message. `commits/read_hooked_message_tests.rs::read_hooked_message_contract`

## read_request
- read defaults: Prefixes diff.autoRefreshIndex=false and sets the stored-object and read environment, no stdin, bounded. `read_request_tests.rs::prefixes_read_config_and_sets_stored_object_and_read_environment`
- On git, class 3 (contract: section 38 rule 6, every read leaves a stale real index untouched): one row per read. `tests/vcs/git_vcs_reads_leave_index.rs::reads_leave_index_untouched`

## read_sparse_file
- Returns the sparse-checkout path and bytes when the file exists. `read_sparse_file_tests.rs::read_sparse_file_contract`
- Returns None when .git exists but sparse-checkout is missing. `read_sparse_file_tests.rs::read_sparse_file_contract`
- Reports the sparse-checkout path and permission error when reading is refused. `read_sparse_file_tests.rs::read_sparse_file_contract`
- Reports no .git of its own when the working copy has no .git entry. `read_sparse_file_tests.rs::read_sparse_file_contract`

## git_added_lines
- Invalid base: refuses before running git. `changes/git_added_lines_tests.rs::added_lines_requests_and_answers`
- Valid base: requests zero-context diff with paths after `--`, parses line ranges and maps a repository error. `changes/git_added_lines_tests.rs::added_lines_requests_and_answers`
- On git, class 3 (contract: added_lines): a path filter limits the reported line ranges. `tests/vcs/git_vcs_file_bytes.rs::added_lines_reports_ranges_and_limits_paths`
- On git, class 1 (spec 24): reports no added lines against the matching stored tip. `tests/vcs/git_vcs_stored_history.rs::added_lines_reads_stored_tree`

## git_changed_between
- Either ID invalid: refuses before running git. `changes/git_changed_between_tests.rs::changed_between_requests_and_answers`
- Valid IDs: requests no-renames name-status, parses deletion and addition, and maps a repository error. `changes/git_changed_between_tests.rs::changed_between_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches changed_between): reports root-relative additions, edits and deletions even from a subfolder. `tests/vcs/git_vcs_history.rs::changed_between_names_an_add_a_change_and_a_delete`
- On git, class 1 (spec 24): reports the edited and added paths hidden by a replacement. `tests/vcs/git_vcs_stored_history.rs::changed_between_reads_stored_trees`

## git_changes
- Missing index: both diff passes use the private path without creating the real index. `changes/git_changes_tests.rs::changes_uses_one_private_index_for_both_passes`
- Sparse index: both diff passes use the private copy without writing or expanding the real index. `changes/git_changes_tests.rs::changes_uses_one_private_index_for_both_passes`
- Revision: copies the index named by git, uses the copy for both diff passes and removes its folder. `changes/git_changes_tests.rs::changes_uses_one_private_index_for_both_passes`
- Invalid revision ID: refuses before any request. `changes/git_changes_tests.rs::changes_resolves_parent_before_status_and_optional_patch`
- LastRevision: absent parent answers None; lookup or status failure propagates; empty status skips the patch; patch failure preserves paths; successful patch preserves text. `changes/git_changes_tests.rs::changes_resolves_parent_before_status_and_optional_patch`
- On git, class 3 (contract: q2): committed, staged and unstaged edits count but untracked files do not. `tests/vcs/git_vcs_changes.rs::changes_since_a_revision_reach_the_working_tree_but_not_untracked_files`
- On git, class 1 (section 1 rule 6; section 24: git's refresh of a touched unchanged file): an empty diff leaves the index bytes and mtime unchanged. `tests/vcs/git_vcs_changes.rs::no_refresh_changes_touched_clean_index`
- On git, class 1 (section 1 rule 6, checked on git: "question 2 in a sparse index whose folder entries lie outside the cone reports the change inside it and leaves the index's bytes as they were"): only the in-cone edit appears and the sparse index stays unchanged. `tests/vcs/git_vcs_changes.rs::no_refresh_changes_sparse_index`
- On git, class 1 (section 1 rule 6, "writes no index"; section 24: what git leaves on disk): a split index with a zero change threshold gains no shared base and keeps its index and shared bytes. `tests/vcs/git_vcs_changes.rs::no_refresh_changes_split_index_new_base_writes_no_shared_base`
- On git, class 1 (spec 24): uses the stored last revision changes despite a replacement or graft. `tests/vcs/git_vcs_stored_history.rs::changes_reads_stored_history`

## git_dirty_paths
- Prefix or status fails: returns the failed request's error; otherwise trims the prefix and returns paths below it. `changes/git_dirty_paths_tests.rs::dirty_paths_requests_and_answers`
- On git, class 1 (spec 24): A replacement does not make clean paths dirty. `tests/vcs/git_vcs_stored_history.rs::dirty_paths_reads_stored_tree`
- On git, class 3 (contract: GitVcs reaches dirty_paths): lists both rename paths and the untracked file relative to the subfolder only. `tests/vcs/git_vcs_listing.rs::dirty_paths_from_a_subfolder_name_both_ends_of_a_rename_and_an_untracked_file`

## git_index_entries
- Lists the whole index without `--sparse`, so git expands a sparse index outside the cone. `changes/git_index_entries_tests.rs::index_entries_requests_and_answers`
- Whole-index listing: requests stage and full names, reads kind, ID and stage, and maps a repository error. `changes/git_index_entries_tests.rs::index_entries_requests_and_answers`
- On git, class 3 (contract: q75): a subfolder query returns kinds and IDs for the whole index. `tests/vcs/git_vcs_index_entries.rs::index_entries_lists_kinds_and_ids_from_below_the_root`
- On git, class 1 (section 10): all conflict stages appear alongside merged paths. `tests/vcs/git_vcs_index_entries.rs::index_entries_lists_all_conflict_stages_beside_merged_paths`
- On git, class 1 (section 10, git's sparse index expansion): paths outside the cone appear as individual files with their blob IDs. `tests/vcs/git_vcs_index_entries.rs::index_entries_expands_sparse_index_outside_the_cone`

## git_tracked_changes
- Tracked-only status: empty is false, a record is true, and a repository failure is an error. `changes/git_tracked_changes_tests.rs::tracked_changes_requests_and_answers`
- On git, class 3 (contract: q3): only staged and unstaged edits below the folder count. `tests/vcs/git_vcs_changes.rs::tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only`
- On git, class 1 (spec 24): A replacement alone reports no tracked changes. `tests/vcs/git_vcs_stored_history.rs::tracked_changes_reads_stored_tree`

## git_tracked_diff
- HEAD exit 1: asks for the empty tree with empty stdin, then diffs against that tree; hash failure propagates. Other HEAD failures do not fall back. `changes/git_tracked_diff_tests.rs::tracked_diff_uses_empty_input_only_for_unborn_head`

## git_tracked_entries
- Whole-index tagged listing: reads a skip-worktree link and maps a repository error. `changes/git_tracked_entries_tests.rs::tracked_entries_requests_and_answers`
- On git, class 3 (contract: tracked_entries): tracked paths distinguish checked-out, missing and left-out files. `tests/vcs/git_vcs_tracked_entries.rs::tracked_entries_gives_each_path_and_its_work_tree_state`

## git_tracks_path
- Unusable path: refuses before any request. `changes/git_tracks_path_tests.rs::tracks_path_requests_and_answers`
- Literal path: passes a leading dash and wildcard after `--` with literal pathspecs; output means true, empty means false, repository failure is an error. `changes/git_tracks_path_tests.rs::tracks_path_requests_and_answers`
- On git, class 3 (contract: q80): Git checks literal paths even for files absent from disk. `tests/vcs/git_vcs_tracks_path.rs::tracks_path_answers_literal_paths`

## git_uncommitted_diff
- Resolved HEAD: pins file modes, preserves binary output and maps diff failure. `changes/git_uncommitted_diff_tests.rs::git_uncommitted_diff_mode_and_bytes`
- class 3 (contract: GitVcs reaches q21): the uncolored diff of a commit, an unborn branch and a clean copy, and Failed 128 outside a repository. `tests/vcs/git_vcs_runner_reads.rs::uncommitted_diff_covers_head_unborn_clean_and_non_repository`
- On git, class 1 (spec 24): A replacement alone yields an empty uncommitted diff. `tests/vcs/git_vcs_stored_history.rs::uncommitted_diff_reads_stored_tree`

## git_uncommitted_diff_as_stored
- Resolved HEAD: leaves file mode unpinned, preserves binary output and maps diff failure. `changes/git_uncommitted_diff_as_stored_tests.rs::git_uncommitted_diff_as_stored_mode_and_bytes`
- On git, class 1 (section 21): stored diffs respect local and global file mode settings. `tests/vcs/git_vcs_uncommitted_diff_as_stored.rs::uncommitted_diff_as_stored_follows_git_configuration`
- On git, class 1 (section 21, the child process the test above drives): ignoring mode changes preserves content edits. `tests/vcs/git_vcs_uncommitted_diff_as_stored.rs::uncommitted_diff_as_stored_child`

## git_untracked_entries
- Unlimited untracked listing: excludes ignored paths, reads NUL-separated names and maps a repository error. `changes/git_untracked_entries_tests.rs::untracked_entries_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches untracked_entries): lists relative names in order, preserving name bytes and the nested repository's trailing slash. `tests/vcs/git_vcs_build_reads.rs::untracked_entries_are_relative_ordered_and_keep_name_bytes`

## git_working_copy_changes
- Whole-copy status: separates changed, untracked and conflicted records, accepts clean output and maps a repository error. `changes/git_working_copy_changes_tests.rs::working_copy_changes_requests_and_answers`
- Class 3 (contract: GitVcs reaches q36): Lists changed and untracked files and leaves ignored ones out. `tests/vcs/git_vcs_working_copy_reads.rs::working_copy_changes_lists_changed_and_untracked_files_and_leaves_ignored_ones_out`
- Class 1 (spec section 1, rule 6: reads touch nothing): Leaves the index unchanged. `tests/vcs/git_vcs_working_copy_reads.rs::working_copy_changes_index_unchanged`
- On git, class 1 (spec 26): a folder whose .git file points at a missing gitdir answers NotAWorkingCopy for working_copy_changes, tree_with_paths, set_index and refs_under. `tests/vcs/git_vcs_broken_gitfile.rs::broken_gitfile_is_not_a_working_copy`

## git_working_tree_diff
- Invalid base: refuses before git runs. `changes/git_working_tree_diff_tests.rs::working_tree_diff_requests_and_answers`
- Valid base: asks for unlimited binary diff, preserves bytes and maps a repository error. `changes/git_working_tree_diff_tests.rs::working_tree_diff_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches working_tree_diff): matches git's empty or binary diff, including staged but not untracked files. `tests/vcs/git_vcs_build_reads.rs::working_tree_diff_matches_git_for_clean_and_changed_trees`
- On git, class 1 (spec 24): A clean diff leaves the stale index unchanged. `tests/vcs/git_vcs_build_reads.rs::working_tree_diff_index_unchanged`
- On git, class 1 (spec 24): the working tree matches the stored tip despite a replacement. `tests/vcs/git_vcs_stored_history.rs::working_tree_diff_reads_stored_tree`

## git_files
- Lists a skip-worktree gitlink as nested without probing the working tree. `changes/git_files_tests.rs::files_requests_and_answers`
- Lists gitlinks as nested repositories. `changes/git_files_tests.rs::files_requests_and_answers`
- Lists ordinary staged entries as tracked. `changes/git_files_tests.rs::files_requests_and_answers`
- Drops a missing skip-worktree file. `changes/git_files_tests.rs::files_requests_and_answers`
- Keeps a present skip-worktree file. `changes/git_files_tests.rs::files_requests_and_answers`
- Splits untracked names on NUL bytes, drops empty entries and keeps trailing slashes. `changes/git_files_tests.rs::files_requests_and_answers`
- On Unix, keeps non-UTF-8 tracked and untracked names byte for byte. `changes/git_files_tests.rs::files_requests_and_answers`
- On Unix, probes skip-worktree paths with the original bytes under `dir`, keeping present files and omitting missing ones. `changes/git_files_tests.rs::files_requests_and_answers`
- Returns a staged listing failure without asking for untracked files. `changes/git_files_tests.rs::files_requests_and_answers`
- Returns an untracked listing failure instead of a partial answer. `changes/git_files_tests.rs::files_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches files): separates tracked files, nested repositories and untracked files while excluding ignored files. `tests/vcs/git_vcs_listing.rs::files_lists_tracked_nested_and_untracked_but_not_ignored`
- On git, class 1 (spec 48): distinct non-UTF-8 index names stay distinct on Unix. `tests/vcs/git_vcs_listing_bytes.rs::files_preserves_distinct_non_utf8_index_names`
- On git, class 1 (spec 48): UTF-8 tracked and untracked names keep their spelling. `tests/vcs/git_vcs_listing_bytes.rs::files_preserves_utf8_names`
- On git, class 1 (spec 48): an untracked name keeps its non-UTF-8 bytes on Linux. `tests/vcs/git_vcs_listing_bytes.rs::files_preserves_non_utf8_untracked_name`
- On git, class 1 (spec 48): only present skip-worktree files with non-UTF-8 names are listed on Linux. `tests/vcs/git_vcs_listing_bytes.rs::files_probes_skip_worktree_with_original_bytes`

## staged_listing
- One bounded recursive listing; a failure is reply_error's answer (NotAWorkingCopy, Failed or Unavailable) with no non-recursive run. `changes/staged_listing_tests.rs::staged_listing_is_one_recursive_run_with_no_fallback`
- Returns the parsed recursive entries with their flags and native path bytes only after a successful plain listing and gitlink check. `changes/staged_listing_tests.rs::staged_listing_is_one_recursive_run_with_no_fallback`
- On git, class 1 (spec 48): tracked files of active submodules keep their prefixes and distinct non-UTF-8 names on Unix; inactive gitlinks stay nested and untracked submodule files are excluded. `tests/vcs/git_vcs_listing_bytes.rs::files_lists_submodules_with_non_utf8_index_names`
- On git, class 1 (spec 48): on Linux the same names on disk remain distinct at both levels. `tests/vcs/git_vcs_listing_bytes.rs::files_lists_submodules_with_non_utf8_on_disk_names`

## account_gitlinks
- An exact 160000 match needs no further request; a slash prefix requires a bounded plain listing in the submodule, with deeper gitlinks checked against the same recursive entries. `changes/account_gitlinks_tests.rs::account_gitlinks_checks_each_recursed_index_against_the_root_listing`
- A missing gitlink or a recursed plain listing that returns NotAWorkingCopy or Failed gives `submodule not listed: <gitlink>` with the whole path from the root, preserving `café` and escaping only invalid bytes as in `caf\xe9`. `changes/account_gitlinks_tests.rs::account_gitlinks_checks_each_recursed_index_against_the_root_listing`
- Root plain listing errors, Unavailable and Stopped propagate unchanged. `changes/account_gitlinks_tests.rs::account_gitlinks_checks_each_recursed_index_against_the_root_listing`
- On git, class 1 (spec 48): a gitfile naming a missing folder fails both questions with `submodule not listed: sub`. `tests/vcs/git_vcs_listing_bytes.rs::submodule_whose_gitfile_names_a_missing_folder_fails`
- On git, class 1 (spec 48): moving the git folder away fails both questions with `submodule not listed: sub`. `tests/vcs/git_vcs_listing_bytes.rs::submodule_whose_git_folder_moved_away_fails`
- On git, class 1 (spec 48): moving a nested git folder away fails both questions with `submodule not listed: a/b`. `tests/vcs/git_vcs_listing_bytes.rs::nested_submodule_whose_git_folder_moved_away_fails`

## require_empty_index
- An absent gitlink must have an empty index and the same top level by bytes after resolving links on both paths before the plain listing runs there. `changes/account_gitlinks_tests.rs::account_gitlinks_checks_each_recursed_index_against_the_root_listing`
- A different canonical top, failure to resolve either path, a nonempty index or a refused check gives `submodule not listed` with the gitlink path; Unavailable and Stopped propagate. `changes/account_gitlinks_tests.rs::account_gitlinks_checks_each_recursed_index_against_the_root_listing`
- On git, class 1 (spec 48): a linked working directory still admits an empty active submodule. `tests/vcs/git_vcs_listing_bytes.rs::empty_index_submodule_through_a_linked_dir_has_no_entries`
- On git, class 1 (spec 48): an empty active submodule contributes neither tracked files nor a nested entry to either question. `tests/vcs/git_vcs_listing_bytes.rs::submodule_with_an_empty_index_has_no_entries`

## git_resolve_revision
- Option-like name: returns None without a request. `reads/git_resolve_revision_tests.rs::resolve_revision_peels_only_non_options`
- Other names: verifies the peeled commit, trims the ID, distinguishes exit 1 from repository failure and rejects blank success. `reads/git_resolve_revision_tests.rs::resolve_revision_peels_only_non_options`
- On git, class 3 (contract: q1): a branch, annotated tag, HEAD and commit ID resolve to the same commit. `tests/vcs/git_vcs_changes.rs::resolve_revision_names_the_commit_of_a_branch_tag_head_or_id`
- On git, class 1 (spec 24): HEAD~1 resolves to the stored parent despite a replacement or graft. `tests/vcs/git_vcs_stored_history.rs::resolve_revision_reads_stored_parent`

## git_nested_repositories
- Staged listing: keeps only gitlinks in order regardless of status tag and propagates listing failure. `working_copy/git_nested_repositories_tests.rs::nested_repositories_keeps_only_gitlinks_in_listing_order`
- On Unix, a gitlink path keeps its non-UTF-8 bytes. `working_copy/git_nested_repositories_tests.rs::nested_repositories_keeps_only_gitlinks_in_listing_order`
- On git, class 1 (spec 48): both nested listings preserve a non-UTF-8 gitlink name on Unix. `tests/vcs/git_vcs_listing_bytes.rs::nested_repositories_preserves_non_utf8_gitlink`
- On git, class 3 (contract: GitVcs reaches nested_repositories): lists gitlink paths and none before a gitlink is present. `tests/vcs/git_vcs_listing.rs::nested_repositories_are_the_gitlinks`

## fixed_diff_request
- Fixed diff settings: Preserves literal config and environment ordering, caller overrides, stdin, policy and the bounded limit. `commits/fixed_diff_request_tests.rs::fixed_diff_request_preserves_order_and_input`

## git_change_identity
- Invalid commit: Refuses an abbreviated id before any run. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`
- Empty patch: Returns None without running patch-id. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`
- Nonempty patch: Sends fixed diff flags and commit attributes, then passes the exact patch bytes to stable patch-id and reads its id. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`
- Git failure: Preserves the exit status from either run. `commits/git_change_identity_tests.rs::git_change_identity_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q44): matches stable patch ids for roots and first-parent merge diffs and returns None for empty changes. `tests/vcs/git_vcs_commit_reads.rs::change_identity`
- On git, class 1 (spec 3, q44): Environment overrides for diff and config leave the patch id unchanged. `tests/vcs/git_vcs_commit_reads.rs::change_identity` `tests/vcs/git_vcs_commit_reads.rs::child_change_identity_hostile_environment`

## git_commit_details
- Invalid commit: Refuses an abbreviated id before any run. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`
- Noncommit object: Refuses a tag without asking for log output. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`
- Stored commit: Requests bounded batch and log reads with stored-object settings and combines the stored message and tree with the logged persons. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`
- Git failure: Preserves the batch or log exit status. `commits/git_commit_details_tests.rs::git_commit_details_requests_and_answers`
- class 1 (section 25): a git held past the stuck limit answers Unavailable. `tests/vcs/git_vcs_failure_signal.rs::commit_details_stopped_at_the_stuck_limit_is_unavailable`
- On git, class 3 (contract: GitVcs reaches q39): root and merge details reconstruct the original commit despite mailmap settings. `tests/vcs/git_vcs_commit_reads.rs::commit_details`
- On git, class 1 (spec 3, q39): handles irregular identities, encodings and empty messages, rejecting undecodable text and NULs requiring recoding. `tests/vcs/git_vcs_commit_reads.rs::commit_details_answers_every_commit_git_reads`
- On git, class 1 (spec 24): returns the original tree and message despite a replacement. `tests/vcs/git_vcs_stored_objects.rs::commit_details_reads_stored_commit`

## git_commit_signature
- Invalid commit: Refuses an abbreviated id before any run and a tag before the log run. `commits/git_commit_signature_tests.rs::git_commit_signature_requests_and_answers`
- Signature verdict: Reads good signer and key fields and distinguishes unsigned from an unchecked signed commit using the stored header and stderr. `commits/git_commit_signature_tests.rs::git_commit_signature_requests_and_answers`
- Git failure: Preserves exit status and distinguishes a missing working copy. `commits/git_commit_signature_tests.rs::git_commit_signature_requests_and_answers`
- Class 1 (section 14, checked on git): An allowed SSH signature returns Good with the signer and SHA256 key fingerprint. `tests/vcs/git_vcs_commit_signature.rs::commit_signature_allowed`
- Class 1 (section 14, checked on git): Without an allowed-signers file a signed commit returns CannotCheck naming gpg.ssh.allowedSignersFile. `tests/vcs/git_vcs_commit_signature.rs::commit_signature_no_signers`
- Class 1 (section 14, checked on git): An unlisted key returns GoodUnknownValidity with the key fingerprint but no signer. `tests/vcs/git_vcs_commit_signature.rs::commit_signature_not_allowed`

## git_commits_between
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_commits_between_tests.rs::git_commits_between_requests_and_answers`
- Walk: Requests oldest-first topological order excluding the base and returns ordered revisions or an empty list. `commits/git_commits_between_tests.rs::git_commits_between_requests_and_answers`
- Unknown endpoint: Preserves exit 128. `commits/git_commits_between_tests.rs::git_commits_between_requests_and_answers`
- class 1 (section 24): git's graft advice stays out of the failure message. `tests/vcs/git_vcs_floor.rs::graft_advice_is_silenced_with_a_graft_file`
- class 1 (section 24, on the git 2.46.0 floor build only): the same on git 2.46.0. `tests/vcs/git_vcs_floor.rs::floor_graft_advice_is_silenced`
- On git, class 3 (contract: GitVcs reaches q40): lists both sides before the merge and nothing for a tip reachable from the base. `tests/vcs/git_vcs_commit_reads.rs::commits_between`
- On git, class 1 (spec 24): an absent base fails without a graft hint. `tests/vcs/git_vcs_stored_objects.rs::no_refresh_stored_commits_between_failure_excludes_graft_hint`

## git_common_ancestor
- Option-like name: Answers None without running git. `commits/git_common_ancestor_tests.rs::git_common_ancestor_requests_and_answers`
- Named comparison: Requests merge-base against HEAD and returns the revision, None on exit 1 or failure on exit 128. `commits/git_common_ancestor_tests.rs::git_common_ancestor_requests_and_answers`
- On git, class 3 (contract: q9): diverged branches share the commit where they split. `tests/vcs/git_vcs_changes.rs::common_ancestor_is_where_a_branch_was_cut`
- On git, class 1 (spec 24): finds the stored parent despite a replacement or graft. `tests/vcs/git_vcs_stored_history.rs::common_ancestor_reads_stored_parents`

## git_first_parent_line
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_first_parent_line_tests.rs::git_first_parent_line_requests_and_answers`
- Walk: Requests oldest-first first-parent traversal excluding the base and returns ordered revisions or an empty list. `commits/git_first_parent_line_tests.rs::git_first_parent_line_requests_and_answers`
- Unknown endpoint: Preserves exit 128. `commits/git_first_parent_line_tests.rs::git_first_parent_line_requests_and_answers`
- class 1 (section 25): a refused request has empty args; git's exit 128 carries its args and no signal. `tests/vcs/git_vcs_failure_signal.rs::first_parent_line_reports_refused_and_exited_git_args`
- On git, class 3 (contract: GitVcs reaches q41): follows first parents while excluding commits reachable through either parent of the base. `tests/vcs/git_vcs_commit_reads.rs::first_parent_line`

## git_is_ancestor
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_is_ancestor_tests.rs::git_is_ancestor_requests_and_answers`
- Reachability: Requests merge-base with is-ancestor and distinguishes success, exit 1 and exit 128. `commits/git_is_ancestor_tests.rs::git_is_ancestor_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q43): recognizes both parents and the commit itself but not descendants or unrelated commits. `tests/vcs/git_vcs_commit_reads.rs::is_ancestor`
- On git, class 1 (spec 24): the stored parent remains an ancestor despite an unrelated replacement. `tests/vcs/git_vcs_stored_objects.rs::is_ancestor_reads_stored_parents`

## git_merge_base
- Invalid endpoints: Refuses either abbreviated id before any run. `commits/git_merge_base_tests.rs::git_merge_base_requests_and_answers`
- Common history: Requests both ids and returns the revision, None on exit 1 or failure on exit 128. `commits/git_merge_base_tests.rs::git_merge_base_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q42): finds the fork or ancestor and returns None for unrelated histories. `tests/vcs/git_vcs_commit_reads.rs::merge_base`

## git_message_trailers
- Trailer read: Sends the message unchanged to no-config interpret-trailers with parse and no-divider, and returns ordered pairs. `commits/git_message_trailers_tests.rs::git_message_trailers_requests_and_answers`
- Failure: Distinguishes a git exit from a run-folder failure without an exit status. `commits/git_message_trailers_tests.rs::git_message_trailers_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q48): unfolds ordered trailers without applying repository, global or system separator settings. `tests/vcs/git_vcs_tree_and_misc_reads.rs::message_trailers`

## git_message_with_trailers
- Invalid input: Refuses NUL messages, unusable keys and line breaks or NUL in values without asking git. `commits/git_message_with_trailers_tests.rs::git_message_with_trailers_refuses_before_any_run`
- Formatting: Sends ordered trailer arguments and unchanged stdin without config, including the empty trailer list, and retains the final newline. `commits/git_message_with_trailers_tests.rs::git_message_with_trailers_requests_and_answers`
- Failure: Distinguishes a git exit from a run-folder failure without an exit status. `commits/git_message_with_trailers_tests.rs::git_message_with_trailers_requests_and_answers`
- Class 1 (section 5 q60, by git's trailer rules): Formats messages with or without trailers as git does without repository configuration. `tests/vcs/git_vcs_object_writes.rs::message_with_trailers_formats_without_repository_config`
- Class 3 (contract: GitVcs reaches q60, declared on VcsReads): GitVcsUnder under the default control formats a message as GitVcs does. `tests/vcs/git_vcs_capability_answers.rs::reads_answers`

## git_revision_distance
- Invalid endpoints: Rejects an option or revision expression before any run. `commits/git_revision_distance_tests.rs::git_revision_distance_requests_and_answers`
- Count: Accepts abbreviated ids, requests the symmetric range and reads the count or exit failure. `commits/git_revision_distance_tests.rs::git_revision_distance_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches revision_distance): counts commits on both sides of a fork and zero for identical tips. `tests/vcs/git_vcs_history.rs::revision_distance_counts_both_sides_of_a_fork`
- On git, class 1 (spec 24): parent and child remain one commit apart despite a replacement or graft. `tests/vcs/git_vcs_stored_history.rs::revision_distance_reads_stored_parents`

## git_series_comparison
- Invalid endpoints: Refuses an abbreviated id in each of the four positions before any run. `commits/git_series_comparison_tests.rs::git_series_comparison_requests_and_answers`
- Comparison: Requests both ranges without color or a single attribute source, replaces invalid UTF-8 and preserves exit failure. `commits/git_series_comparison_tests.rs::git_series_comparison_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q45): returns uncolored range differences despite color.ui=always. `tests/vcs/git_vcs_commit_reads.rs::series_comparison`
- On git, class 3 (contract: GitVcs reaches q45): preserves the old-to-new direction. `tests/vcs/git_vcs_commit_reads.rs::series_comparison`

## git_can_replay
- Capability: Probes the named program and maps present and missing usage to true and false. `replay/git_can_replay_tests.rs::git_can_replay_requests_and_answers`
- Failure: Propagates failed usage and unavailable program answers. `replay/git_can_replay_tests.rs::git_can_replay_requests_and_answers`

## git_replay_usage
- Kept answers: Reuses present and missing answers for the same program across directories, asking only Program on the second call. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`
- Failed probe: Asks again for the same program after a failed answer. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`
- Unavailable program: Asks for no output when program lookup fails. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`
- Probe request: Uses bounded replay help with stored-object environment and no stdin. `replay/git_replay_usage_tests.rs::git_replay_usage_caches_only_successful_probes`

## git_tree_entry
- Invalid input: Refuses an abbreviated tree, empty path, trailing slash, NUL, or a `.` or `..` part before any run, and non-Unicode paths on Windows. `trees/git_tree_entry_tests.rs::git_tree_entry_requests_and_answers`
- Literal path: Requests a leading-dash wildcard literally and preserves non-UTF-8 path bytes on Unix. `trees/git_tree_entry_tests.rs::git_tree_entry_requests_and_answers`
- Entry: Returns the link itself, None for absent output and Failed for the git exit failure. `trees/git_tree_entry_tests.rs::git_tree_entry_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q46): returns matching entry ids and kinds from commit and tree roots and None for absent paths. `tests/vcs/git_vcs_tree_and_misc_reads.rs::tree_entry`

## git_bytes_only_reached_by
- empty and invalid refs: Returns zero for no refs and refuses non-full names, revision expressions, globs, whitespace and NUL before running git. `reads/git_bytes_only_reached_by_tests.rs::bytes_only_reached_by_requests_and_answers`
- disk usage: Sends ordered exclusions and positive refs, parses a decimal count, rejects invalid and overflowing counts and preserves the unknown-ref failure. `reads/git_bytes_only_reached_by_tests.rs::bytes_only_reached_by_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q50): counts disk bytes of unique objects but not shared ones. `tests/vcs/git_vcs_tree_and_misc_reads.rs::bytes_only_reached_by`

## git_file_at_revision
- refusals: Rejects invalid revision ids before running git, whatever the path. `reads/git_file_at_revision_tests.rs::file_at_revision_requests_and_answers`
- dash path: Requests a path starting with `-` as `<revision>:./<path>` like any other. `reads/git_file_at_revision_tests.rs::file_at_revision_requests_and_answers`
- text: Requests the directory-relative object, preserves whitespace, replaces invalid UTF-8 and distinguishes absence from repository errors. `reads/git_file_at_revision_tests.rs::file_at_revision_requests_and_answers`
- On git, class 1 (section 1 rule 4): a path starting with `-` answers its file, from the top and from a folder; a missing one answers None. `tests/vcs/git_vcs_file_at_revision.rs::file_at_revision_takes_a_dash_path_as_it_is`
- On git, class 3 (contract: file_at_revision): committed text keeps its spaces and blank lines; a path the revision lacks and a file only on disk both answer None. `tests/vcs/git_vcs_file_at_revision.rs::a_committed_file_is_its_exact_text_untrimmed`
- On git, class 1 (spec 24): reads the child's text rather than the replacement's. `tests/vcs/git_vcs_stored_history.rs::file_at_revision_reads_stored_tree`

## git_file_bytes_at_revision
- refusals: Rejects invalid revision ids before running git, whatever the path. `reads/git_file_bytes_at_revision_tests.rs::file_bytes_at_revision_requests_and_answers`
- dash path: Requests a path starting with `-` as `<revision>:./<path>` like any other. `reads/git_file_bytes_at_revision_tests.rs::file_bytes_at_revision_requests_and_answers`
- bytes: Requests the directory-relative object with quoting disabled, retains raw bytes and distinguishes absence from repository errors. `reads/git_file_bytes_at_revision_tests.rs::file_bytes_at_revision_requests_and_answers`
- On git, class 1 (section 1 rule 4): a path starting with `-` answers its file, from the top and from a folder; a missing one answers None. `tests/vcs/git_vcs_file_bytes.rs::file_bytes_at_revision_takes_a_dash_path_as_it_is`
- On git, class 3 (contract: file_bytes_at_revision): paths are folder-relative and binary bytes stay intact. `tests/vcs/git_vcs_file_bytes.rs::file_bytes_at_revision_preserves_bytes_and_resolves_paths_from_the_directory`
- On git, class 1 (section 1 rule 6): a missing blob fails without a lazy fetch. `tests/vcs/git_vcs_file_bytes.rs::file_bytes_at_revision_does_not_fetch_missing_blob`
- On git, class 1 (spec 24): reads the child's bytes rather than the replacement's. `tests/vcs/git_vcs_stored_history.rs::file_bytes_at_revision_reads_stored_tree`

## git_file_kind_settings
- settings: Requests Boolean configuration records and reads the last value per key. `reads/git_file_kind_settings_tests.rs::file_kind_settings_requests_and_answers`
- exits: Exit 1 supplies platform defaults and a bad Boolean preserves git's failure. `reads/git_file_kind_settings_tests.rs::file_kind_settings_requests_and_answers`
- On git, class 1 (section 20): file mode and symlink settings follow Git configuration. `tests/vcs/git_vcs_file_kind_settings.rs::file_kind_settings_follow_git_configuration`
- On git, class 1 (section 20, the child process the test above drives): effective settings agree with the modes Git stages. `tests/vcs/git_vcs_file_kind_settings.rs::file_kind_settings_child`

## git_files_at_revision
- revision refusal: Invalid revision ids never reach git. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`
- tree listing: Requests the full recursive NUL-delimited tree with -l in one run or returns the repository error. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`
- sizes: Reads byte sizes for files, executables and links, and None for nested repositories. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`
- malformed size: Returns Failed naming the record without another request. `reads/git_files_at_revision_tests.rs::files_at_revision_requests_and_answers`
- On git, class 3 (contract: files_at_revision): each revision lists its whole tree from a subfolder. `tests/vcs/git_vcs_revision_contents.rs::files_at_revision_lists_the_whole_tree_at_each_revision`
- On git, class 1 (spec 24): lists the stored tree including the file absent from the replacement. `tests/vcs/git_vcs_stored_history.rs::files_at_revision_reads_stored_tree`
- On git, class 1 (spec 42): lists every path with its stored bytes and replaces invalid UTF-8 only for display. `tests/vcs/git_vcs_revision_contents.rs::files_at_revision_keeps_stored_path_bytes`

## git_listing_size
- refusals: Rejects incomplete or invalid revision ids and option-like or NUL-containing paths before running git. `reads/git_listing_size_tests.rs::listing_size_requests_and_answers`
- counted requests: Each listing variant requests its exact command with paging and colour disabled, literal paths, no lazy fetch and a bounded count. `reads/git_listing_size_tests.rs::listing_size_requests_and_answers`
- outcomes: Returns the successful count, maps a repository error, preserves runner unavailability and retains failed exit details. `reads/git_listing_size_tests.rs::listing_size_requests_and_answers`
- On git, class 1 (spec 24): counts log characters including the replacement message and patch. `tests/vcs/git_vcs_stored_history.rs::listing_size_sees_replacement`
- On git, class 1 (spec 37): LogWithPatches from the root to the commit two above it counts the same with an inherited GIT_GRAFT_FILE that gives that commit no parent as with it unset. `tests/vcs/git_vcs_stored_history.rs::listing_size_ignores_inherited_graft`
- On git, class 3 (contract: GitVcs reaches q51): counts characters rather than bytes in plain log, diff and status output. `tests/vcs/git_vcs_tree_and_misc_reads.rs::listing_size`
- On git, class 1 (spec 24 and q51): measuring status leaves the stale index unchanged. `tests/vcs/git_vcs_tree_and_misc_reads.rs::listing_size_status_index_unchanged`
- On git, class 1 (spec 24 and q51): measuring a working copy diff leaves the stale index unchanged. `tests/vcs/git_vcs_tree_and_misc_reads.rs::listing_size_diff_to_working_copy_index_unchanged`

## git_revision
- environment: Requests HEAD with stored-object variables followed by the caller's read environment or no additional variables for writes. `reads/git_revision_tests.rs::revision_requests_and_answers`
- answer: Trims the revision, rejects an empty answer and preserves NotAWorkingCopy. `reads/git_revision_tests.rs::revision_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches revision): returns HEAD from the root or a subfolder and NotAWorkingCopy outside. `tests/vcs/git_vcs_history.rs::revision_is_the_checked_out_commit_and_none_outside_a_working_copy`

## object_batch_request
- validation: No ids builds no request, a bad id refuses the batch, and valid ids keep order and repeats on stdin. `reads/object_batch_request_tests.rs::batch_request_validates_and_orders_ids`

## git_stored_file_size
- refusals: Checks the revision (`not a revision id`) and the path (q46's rules: empty, trailing `/`, NUL, or a `.` or `..` part answer `not a usable tree path`) before git runs. `reads/git_stored_file_size_tests.rs::stored_file_size_requests_and_answers`
- request: Runs one bounded `git cat-file --batch-check -Z` in q14's environment with `<revision>:<path>\0` on stdin, never in an argument. `reads/git_stored_file_size_tests.rs::stored_file_size_requests_and_answers`
- answers: A blob (file or link) answers its size with no byte read; a folder or submodule answers `Failed("not a file")`. `reads/git_stored_file_size_tests.rs::stored_file_size_requests_and_answers`
- missing: Only on a `missing` record, runs q46's bounded `ls-tree` (no blob read): no entry answers None; a file, executable file or link answers `Failed("blob not in store")`; a folder or submodule answers `Failed("not a file")`. A found file costs one git run, a missing one two. `reads/git_stored_file_size_tests.rs::stored_file_size_requests_and_answers`
- On git, class 1 (spec 47): answers sizes for a file, an empty file, a link, non-UTF-8 and newline names, None for an absent path, and `not a file` for a folder and an absent submodule. `tests/vcs/git_vcs_stored_file.rs::stored_file_size`
- On git, class 1 (spec 47): refuses `./` and `../` paths before git runs, from the root and from a subfolder. `tests/vcs/git_vcs_stored_file.rs::stored_file_dot_segments`
- On git, class 1 (spec 47, checked in a blob:none clone): an absent blob answers `blob not in store` without fetching it; an absent path answers None. `tests/vcs/git_vcs_stored_file.rs::stored_file_partial_clone`
- On git, class 1 (spec 47): a missing path longer than 1024 bytes answers None. `tests/vcs/git_vcs_stored_file.rs::stored_file_long_missing_path`

## git_stored_contents_up_to
- refusals: No ids and invalid ids run nothing; a missing object or wrong object count is Failed. `reads/git_stored_contents_up_to_tests.rs::stored_contents_up_to_requests_and_answers`
- batch: Sends every id with stored-object read variables and unlimited duration, passing the per-object byte limit even at zero. `reads/git_stored_contents_up_to_tests.rs::stored_contents_up_to_requests_and_answers`
- On git, class 1 (spec 42): Reads past a blob larger than the read buffer and returns its prefix followed by the next blob. `tests/vcs/git_vcs_stored_objects.rs::stored_contents_up_to_reads_past_large_blob`

## git_stored_contents
- refusals: Empty input returns no objects and an invalid id refuses the whole batch before git runs. `reads/git_stored_contents_tests.rs::stored_contents_requests_and_answers`
- batch: Sends ordered newline-delimited ids on stdin with unlimited duration and stored-object read variables, reads binary contents and rejects missing objects. `reads/git_stored_contents_tests.rs::stored_contents_requests_and_answers`
- class 1 (section 25): a git killed by an outside signal answers Failed with the signal, no exit status and git's args. `tests/vcs/git_vcs_failure_signal.rs::stored_contents_reports_an_outside_signal_and_git_args`
- On git, class 1 (spec 1, checked on git in a blob:none clone): A missing blob fails without fetching it. `tests/vcs/git_vcs_stored_objects.rs::stored_contents_does_not_fetch_missing_blob`
- On git, class 1 (spec 24): returns the original blob bytes despite a replacement. `tests/vcs/git_vcs_stored_objects.rs::stored_contents_reads_stored_blob`

## git_system_version
- version: Requests git version, retains the vendor suffix and compares the numeric version with the write floor. `reads/git_system_version_tests.rs::system_version_requests_and_answers`
- errors: Rejects malformed, empty and non-UTF-8 replies and preserves unavailability. `reads/git_system_version_tests.rs::system_version_requests_and_answers`
- class 3 (contract: GitVcs reaches q71): the version git reports and whether it meets the 2.46.0 floor. `tests/vcs/git_vcs_process_cap.rs::system_version`
- On git, class 1 (spec 26): returns git's version outside a repository. `tests/vcs/git_vcs_missing_folder.rs::system_version_outside_a_repository`

## git_is_valid_ref_name
- local rejection: Empty, option-like, non-full and NUL-containing names return false without git. `refs/git_is_valid_ref_name_tests.rs::is_valid_ref_name_requests_and_answers`
- git validation: Requests check-ref-format, maps success and exit 1 to true and false and preserves other failures. `refs/git_is_valid_ref_name_tests.rs::is_valid_ref_name_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q33): accepts branch and nested tag names and rejects invalid ref components. `tests/vcs/git_vcs_refs.rs::is_valid_ref_name_follows_gits_ref_name_rules`

## git_ref_value
- name refusal: A non-full name fails without git. `refs/git_ref_value_tests.rs::ref_value_requests_and_answers`
- exact lookup: Requests verified full-name lookup with caller-specific environment and distinguishes a matching id, a missing ref and a repository error. `refs/git_ref_value_tests.rs::ref_value_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q31): returns branch and symbolic target ids, an unpeeled tag id and None for absent or corrupt refs. `tests/vcs/git_vcs_refs.rs::ref_value_answers_a_branch_a_symbolic_refs_target_and_none_for_absent_or_corrupt`

## git_refs_under
- prefix refusal: A nonempty prefix outside refs fails without git. `refs/git_refs_under_tests.rs::refs_under_requests_and_answers`
- matching: Requests an unlimited ref listing, preserves order for an empty prefix, filters partial names and returns no unmatched refs. `refs/git_refs_under_tests.rs::refs_under_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q32): matches partial names in git order without peeling tags. `tests/vcs/git_vcs_refs.rs::refs_under_lists_names_starting_with_the_prefix_in_gits_order_tags_unpeeled`

## git_checked_out
- branch and revision: Requests both headers in one status run and distinguishes attached, detached and unborn states. `working_copy/git_checked_out_tests.rs::checked_out_requests_and_answers`
- errors: Rejects an undisplayable HEAD and distinguishes repository errors from other failed exits. `working_copy/git_checked_out_tests.rs::checked_out_requests_and_answers`
- Class 3 (contract: GitVcs reaches q35): Names the branch and commit on a branch, detached, unborn and linked. `tests/vcs/git_vcs_working_copy_reads.rs::checked_out_names_the_branch_and_commit_on_a_branch_detached_unborn_and_linked`
- Class 1 (spec section 1, rule 6: reads touch nothing): Leaves the index unchanged. `tests/vcs/git_vcs_working_copy_reads.rs::checked_out_index_unchanged`

## git_own_store
- path: Requests the absolute git directory and removes one trailing newline without trimming spaces. `working_copy/git_own_store_tests.rs::own_store_requests_and_answers`
- errors: Rejects empty and invalid UTF-8 paths and preserves NotAWorkingCopy. `working_copy/git_own_store_tests.rs::own_store_requests_and_answers`
- Class 3 (contract: GitVcs reaches q34): The main .git or the linked copy's own folder. `tests/vcs/git_vcs_working_copy_reads.rs::own_store_is_the_main_dot_git_or_the_linked_copys_own_folder`

## git_shared_store
- path: Requests the common directory, joins relative paths without canonicalization and retains absolute paths. `working_copy/git_shared_store_tests.rs::shared_store_requests_and_answers`
- errors: Rejects empty and invalid UTF-8 paths and preserves NotAWorkingCopy. `working_copy/git_shared_store_tests.rs::shared_store_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches shared_store): main and linked working copies return the same git directory. `tests/vcs/git_vcs_worktrees.rs::a_checkout_and_its_linked_worktree_share_one_store`

## git_sibling_working_copies
- listing: Requests porcelain worktree records and preserves ordered roots, revisions and attached or detached branch state. `working_copy/git_sibling_working_copies_tests.rs::sibling_working_copies_requests_and_answers`
- repository error: Returns NotAWorkingCopy outside a repository. `working_copy/git_sibling_working_copies_tests.rs::sibling_working_copies_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches q38): lists both roots with their distinct revisions and full branch names. `tests/vcs/git_vcs_worktrees.rs::sibling_working_copies_list_each_with_its_revision_and_branch`

## git_working_copy_root
- path: Requests the top-level directory and removes exactly one trailing newline. `working_copy/git_working_copy_root_tests.rs::working_copy_root_requests_and_answers`
- errors: Rejects empty and invalid UTF-8 paths and preserves NotAWorkingCopy. `working_copy/git_working_copy_root_tests.rs::working_copy_root_requests_and_answers`
- On git, class 3 (contract: GitVcs reaches working_copy_root): finds the root from a subfolder and preserves leading and trailing spaces. `tests/vcs/git_vcs_worktrees.rs::working_copy_root_from_a_subfolder`
- On git, class 1 (spec 26): Without git on PATH an existing folder returns Unavailable. `tests/vcs/git_vcs_missing_folder.rs::no_git_on_path_answers_unavailable` `tests/vcs/git_vcs_missing_folder.rs::child_without_git_answers_unavailable`

## git_partial_paths
- cone listing: Requests forced cone mode then raw patterns, reads ordered folders and empty cones and rejects identical nonempty output as non-cone. `sparse/git_partial_paths_tests.rs::partial_paths_requests_and_answers`
- failures: Stops after a failed first request and preserves errors from either run. `sparse/git_partial_paths_tests.rs::partial_paths_requests_and_answers`
- Class 3 (contract: GitVcs reaches q37): Lists the cone and refuses non-cone and whole copies. `tests/vcs/git_vcs_working_copy_reads.rs::partial_paths_lists_the_cone_and_refuses_non_cone_and_whole_copies`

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
- Uses the absolute directory for exit 128 outside a repository, in either no-working-copy wording. `git_config_origin_tests.rs::reads_setting_and_resolves_relative_origin`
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
- On git, class 1 (spec 28): returns the winning value, scope and absolute source path across git configuration levels and includes. `tests/vcs/git_vcs_config_origin.rs::config_origin_follows_git_configuration` `tests/vcs/git_vcs_config_origin.rs::config_origin_child`

## git_uncommitted_paths
- Quotes names for hash-object and pairs each ID with the original path bytes. `changes/git_uncommitted_paths_tests.rs::hashes_present_paths_and_preserves_raw_names_and_failures`
- Propagates the hash-object failure for an unreadable file. `changes/git_uncommitted_paths_tests.rs::hashes_present_paths_and_preserves_raw_names_and_failures`
- On Unix, sorts a non-UTF-8 index-only name with its bytes intact and reports it as missing. `changes/git_uncommitted_paths_tests.rs::hashes_present_paths_and_preserves_raw_names_and_failures`
- On Unix, sends a present non-UTF-8 untracked name to hash-object with its raw bytes quoted and pairs the ID with those same bytes. `changes/git_uncommitted_paths_tests.rs::hashes_present_paths_and_preserves_raw_names_and_failures`
- Asks bounded NUL-delimited status for all paths under the directory without renames. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`
- Stops on clean status with no further reads. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`
- Reports NotAWorkingCopy outside a repository. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`
- Propagates other status failures. `git_uncommitted_paths_tests.rs::reads_status_before_looking_up_the_top`
- On git, class 3 (contract: uncommitted_paths): only paths below the subfolder appear, relative to the repository root. `tests/vcs/git_vcs_uncommitted_paths.rs::uncommitted_paths_from_a_subfolder_lists_only_its_paths_relative_to_the_top`
- On git, class 1 (spec 24): A replacement alone yields no uncommitted paths. `tests/vcs/git_vcs_stored_history.rs::uncommitted_paths_reads_stored_tree`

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
- A link to neither a file nor a folder is None. `git_own_repository_tests.rs::classifies_entry`

## git_worktree_link
- Checks presence without following links; missing is Absent. `git_worktree_link_tests.rs::locates_worktree`
- A folder or link to one is Folder. `git_worktree_link_tests.rs::locates_worktree`
- A dangling link is Unknown. `git_worktree_link_tests.rs::locates_worktree`
- Unreadable files are Unknown. `git_worktree_link_tests.rs::locates_worktree`
- Requires a target on the first gitdir line. `git_worktree_link_tests.rs::locates_worktree`
- Resolves the admin folder by name even when removed. `git_worktree_link_tests.rs::locates_worktree`
- Resolves the common folder relative to admin using the trimmed first line. `git_worktree_link_tests.rs::locates_worktree`
- Missing, unreadable or empty commondir gives no common folder. `git_worktree_link_tests.rs::locates_worktree`
- Class 3 (contract: GitVcs reaches q82): Answers a main and a linked copy's own entry, and a removed admin folder. `tests/vcs/git_vcs_worktree_link.rs::worktree_link_answers_own_entry`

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
- On git, class 1 (spec 86): watches HEAD and the loose ref, substituting the heads folder while packed and retaining packed-refs after a commit. `tests/vcs/git_vcs_head_watch_paths.rs::loose_packed_and_new_loose_branch`
- On git, class 1 (spec 86): the main checkout watches the common table list and a linked checkout watches its own list first. `tests/vcs/git_vcs_head_watch_paths.rs::reftable_main_and_linked_stacks`
- On git, class 1 (spec 86): A commit, branch switch and detach each change a watched path. `tests/vcs/git_vcs_head_watch_paths.rs::watched_paths_change_for_commit_switch_and_detach`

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
- On git, class 1 (section 15, q79): sparse state agrees with Git across index layouts. `tests/vcs/git_vcs_is_sparse.rs::is_sparse_answers_index_states`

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
- Class 1 (spec section 16, question 84's tests: equal to git sparse-checkout check-rules): Matches git path by path. `tests/vcs/git_vcs_sparse_leaves_out.rs::sparse_leaves_out_matches_git`

## git_sparse_watch_paths
- Watches patterns, index, config and config.worktree in order without reading their contents. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- A dangling patterns link counts as present. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- Missing index selects the own git directory. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- Missing info selects the own git directory for patterns. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- Missing info and index select the own git directory once. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- Missing patterns select info when present. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- Missing config files are omitted. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- A separate admin directory doubles as common without commondir. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- A linked worktree watches common config and its own patterns, index and config.worktree. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- Absent .git fails with no .git of its own. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- A dangling .git link or unrecognized text fails naming .git. `git_sparse_watch_paths_tests.rs::watches_sparse_set`
- Class 1 (spec section 44, question 98): Checks the full copy’s paths before and after sparse-checkout set. `tests/vcs/git_vcs_sparse_watch_paths.rs::sparse_watch_paths_full_copy`
- Class 1 (spec section 44, question 98): Checks a linked worktree’s paths before and after its own set. `tests/vcs/git_vcs_sparse_watch_paths.rs::sparse_watch_paths_linked_worktree`
- Class 1 (spec section 44, question 98): A watched path changes on set, disable, set --no-cone and a worktree cone setting change. `tests/vcs/git_vcs_sparse_watch_paths.rs::sparse_watch_paths_change_with_the_set`
- Class 1 (spec section 44, question 98): A zero deadline or cancellation stops before any read. `tests/vcs/git_vcs_sparse_watch_paths.rs::sparse_watch_paths_stops_before_reading`

## git_sparse_patterns
- Reads the linked worktree’s own patterns in file order. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Missing patterns give an empty list without skipping config. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Missing own .git fails before git runs. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Unreadable or non-UTF-8 patterns fail naming the file before git runs. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Requests one bounded boolean config read in the given folder and policy without stdin. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Takes true and false from NUL-ended output, independently of the patterns. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Exit 1 defaults to false. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Malformed output fails naming the output. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Exit 128 preserves git’s words and status. `git_sparse_patterns_tests.rs::sparse_patterns_requests_and_answers`
- Class 1 (spec section 43, question 97): Matches git’s patterns and cone setting. `tests/vcs/git_vcs_sparse_patterns.rs::sparse_patterns_match_git`
- Class 1 (spec section 43, question 97): Covers disabled checkout, missing file, unset or invalid setting and missing own .git. `tests/vcs/git_vcs_sparse_patterns.rs::sparse_patterns_alone_rows`

## git_ignore_rule_files
- Asks for core.excludesFile with the bounded read configuration and policy. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- Lists the main or linked working copy’s own exclude before the home-expanded configured path. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- Without a local .git lists only the configured path. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- An unset key adds no path, with or without a local exclude. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- A failed configuration reply leaves the local exclude alone or fails without one. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- A runner error propagates even when a local exclude exists. `src/ignore/git_ignore_rule_files_tests.rs::ordered_paths`
- On git, class 3 (contract: GitVcs reaches ignore_rule_files): lists info/exclude before core.excludesFile and expands a leading tilde when home is available. `tests/vcs/git_vcs_listing.rs::ignore_rule_files_are_info_exclude_then_core_excludes_file_with_a_tilde_expanded`

## git_ignore_rule_files_by_role
- Asks for core.excludesFile with the bounded read configuration and policy. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- Lists RepositoryExclude then ExcludesFile in a main working copy. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- Lists WorkingCopyExclude first in a linked copy and resolves the common exclude from commondir. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- An unreadable commondir supplies no RepositoryExclude. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- Without a local .git lists only ExcludesFile. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- A failed configuration reply leaves local excludes alone or fails without them. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- A runner error propagates even when a local exclude exists. `src/ignore/git_ignore_rule_files_by_role_tests.rs::ordered_roles`
- On git, class 3 (contract: q81): ignore files appear by role in reading order. `tests/vcs/git_vcs_ignore_rule_files_by_role.rs::ignore_rule_files_by_role_answers_in_reading_order`

## git_is_ignored
- Runs bounded check-ignore -q on a relative path made absolute under the supplied folder. `src/ignore/git_is_ignored_tests.rs::check_path`
- An absolute path stays absolute. `src/ignore/git_is_ignored_tests.rs::check_path`
- Falls back to the joined path when absolute fails. `src/ignore/git_is_ignored_tests.rs::check_path`
- Exit zero means ignored and exit one means visible. `src/ignore/git_is_ignored_tests.rs::check_path`
- Other exits and runner failures return errors. `src/ignore/git_is_ignored_tests.rs::check_path`
- On git, class 3 (contract: GitVcs reaches is_ignored): applies working copy rules to relative and absolute paths. `tests/vcs/git_vcs_listing.rs::is_ignored_reads_the_working_copys_rules`

## git_ignored_folders
- Asks ls-files for ignored entries with standard excludes, directory collapsing and NUL separators. `src/ignore/git_ignored_folders_tests.rs::listing`
- Retains both a collapsed folder and its listed children in git order. `src/ignore/git_ignored_folders_tests.rs::listing`
- The whole working directory is not an entry. `src/ignore/git_ignored_folders_tests.rs::listing`
- Git and runner failures propagate. `src/ignore/git_ignored_folders_tests.rs::listing`
- Keeps the trailing `/` byte and, on Unix, non-UTF-8 bytes of an ignored folder. `src/ignore/git_ignored_folders_tests.rs::listing`
- Off Unix, one non-UTF-8 folder fails the listing with `Failed("path is not valid UTF-8: caf\xe9/")`, including the trailing slash. `src/ignore/git_ignored_folders_tests.rs::listing`
- On git, class 1 (spec 48): a non-UTF-8 ignored folder keeps its bytes and trailing `/` on Linux. `tests/vcs/git_vcs_listing_bytes.rs::ignored_folders_preserves_non_utf8_and_trailing_slash`
- On git, class 3 (contract: GitVcs reaches ignored_folders): collapses an ignored folder while listing individual ignored files elsewhere. `tests/vcs/git_vcs_listing.rs::ignored_folders_collapse_a_wholly_ignored_folder`

## git_untracked_folders
- Asks ls-files for other entries with standard excludes, directory collapsing and NUL separators. `src/ignore/git_untracked_folders_tests.rs::listing`
- Keeps collapsed folders and loose files in git order. `src/ignore/git_untracked_folders_tests.rs::listing`
- The whole working directory is not an entry. `src/ignore/git_untracked_folders_tests.rs::listing`
- Git and runner failures propagate. `src/ignore/git_untracked_folders_tests.rs::listing`
- Keeps the trailing `/` byte and, on Unix, non-UTF-8 bytes of an untracked folder. `src/ignore/git_untracked_folders_tests.rs::listing`
- On git, class 1 (spec 48): a non-UTF-8 untracked folder keeps its bytes and trailing `/` on Linux. `tests/vcs/git_vcs_listing_bytes.rs::untracked_folders_preserves_non_utf8_and_trailing_slash`
- On git, class 3 (contract: GitVcs reaches untracked_folders): collapses a wholly untracked folder but lists loose files elsewhere. `tests/vcs/git_vcs_listing.rs::untracked_folders_collapse_a_wholly_untracked_folder`
- On git, class 1 (spec 3, q36): lists an untracked clone once with a trailing slash. `tests/vcs/git_vcs_listing.rs::untracked_folders_list_an_untracked_clone_as_one_entry`

## git_folder_ignored_files
- Uses subfolder rules for matching files relative to the root. `src/ignore/git_folder_ignored_files_tests.rs::local_rules`
- An empty folder returns no files. `src/ignore/git_folder_ignored_files_tests.rs::local_rules`
- On git, class 1 (section 16, q83): ignored files match Git without following symlinks. `tests/vcs/git_vcs_folder_ignored_files.rs::folder_ignored_files_matches_git`

## git_folder_ignored_folders
- Uses subfolder rules and stops before reading a matching folder. `src/ignore/git_folder_ignored_folders_tests.rs::local_rules`
- An empty folder returns no folders. `src/ignore/git_folder_ignored_folders_tests.rs::local_rules`
- On git, class 1 (section 22): Git ignores each listed folder but not its parent. `tests/vcs/git_vcs_folder_ignored_folders.rs::folder_ignored_folders_matches_git`

## folder_entries
- Builds slash-separated relative paths for files and folders. `src/ignore/folder_entries_tests.rs::entries`
- Skips .git and both file and folder forms of .jj. `src/ignore/folder_entries_tests.rs::entries`
- Treats links as files without following them. `src/ignore/folder_entries_tests.rs::entries`
- Names an unreadable folder or missing entry in Failed. `src/ignore/folder_entries_tests.rs::entries`
- Off Unix, a name that is not UTF-8 returns `Failed("path is not valid UTF-8: <entry>")` through `path_from_bytes`, with the path relative to the folder and each bad byte as `\xNN` (a lone surrogate reads `sub/\xed\xa0\x80`). `src/ignore/folder_entries_tests.rs::entries_off_unix_name`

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
- Answers the NUL-separated paths it marked, empty when none. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- Under Bounded the update runs BoundedWrite; any other limit is kept. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- With only_absent, presence is read without following links; files, folders and links on disk are kept. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- A missing path and a path beneath a regular file are absent. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`
- With absent-only marking, a path whose kind cannot be read for another reason than missing answers Failed naming it, before any update. `mark_outside_cone_tests.rs::mark_outside_cone_selects_only_outside_entries`

## git_record_nested_repository
- A revision that is not an object id is refused before any run, the empty path too. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`
- An empty path is refused before any run. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`
- Index lock paths, then the unlimited update-index with one literal --cacheinfo argument, GIT_ENV_STORED and no stdin, wrapped by locks_left_after. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`
- Ok; a failed start, a non-zero exit, NotAWorkingCopy and Unavailable answered as git's reply reads. `git_record_nested_repository_tests.rs::git_record_nested_repository_requests_and_answers`
- class 3 (contract: GitVcs reaches q23): stages a pin with no folder. `tests/vcs/git_vcs_runner_writes.rs::record_nested_repository_stages_a_pin_without_a_folder`

## git_track_paths_with_kinds
- No paths is Ok with no run. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- A path holding NUL, then a Folder kind, is refused before any run. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- The index lock paths wrap only the literal forced add and the index write. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- Names NUL-joined on stdin; the prefix read bounded; the listing and the write unlimited; GIT_ENV_STORED on every run and GIT_READ_CONFIG on the reads. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- Each path written with the listing's object, the prefix and its kind's mode, in the caller's order. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- A malformed listing, a path missing from it and a gitlink/kind mismatch either way stop before the index write. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- Ok, Unavailable and git's refusal at each run. `git_track_paths_with_kinds_tests.rs::git_track_paths_with_kinds_requests_and_answers`
- class 1 (section 20): records each kind whatever core.fileMode and core.symlinks say; a real link is staged 120000 as the same blob. `tests/vcs/git_vcs_runner_writes.rs::track_paths_with_kinds_records_each_kind_whatever_the_config`
- class 1 (section 11): a stop while git holds index.lock names no lock once git has removed it. `tests/vcs/git_vcs_under_locks.rs::track_paths_with_kinds_releases_index_lock`

## git_stage_all
- Index lock paths, then the unlimited add -A -- . with hooks off, GIT_ENV_STORED and no stdin, wrapped by locks_left_after. `git_stage_all_tests.rs::git_stage_all_requests_and_answers`
- Ok; a failed start, a non-zero exit, NotAWorkingCopy (exit 128, not a git repository) and Unavailable. `git_stage_all_tests.rs::git_stage_all_requests_and_answers`
- Class 3 (contract: GitVcs reaches q29): Stages new files including .gitignore but leaves ignored files out. `tests/vcs/git_vcs_commit_writes.rs::stage_all_adds_new_changed_and_deleted_files_and_leaves_ignored_ones_out`
- class 1 (section 5, rule 2): a hooks path in the user's global configuration runs no hook. `tests/global_hooks.rs::a_global_hooks_path_runs_no_hook_in_make_repository_stage_all_or_commit_index`
- class 1 (section 11): a stop while git holds index.lock names no lock once git has removed it. `tests/vcs/git_vcs_under_locks.rs::stage_all_releases_index_lock`
- class 1 (section 11, Windows): a write killed while it holds index.lock keeps it and names it. `tests/vcs/git_vcs_under_locks.rs::stage_all_windows_names_index_lock`

## git_commit_index
- An empty name or email, a line break or NUL in either, and NUL in the message are refused before any run. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- An unarmed call reads no branch and locks HEAD and the index. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- An armed call reads the branch (bounded symbolic-ref) and locks it too; a detached HEAD (exit 1) locks HEAD alone. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- A refused, Unavailable, empty or non-UTF-8 branch read stops before the commit. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- Only the commit is wrapped by locks_left_after: unlimited, unsigned, no hooks, empty allowed, the identity set and the dates removed. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- A failed start or wait, Unavailable, exit 128 outside a repository (NotAWorkingCopy) and a non-zero exit with stdout, stderr, args and status. `git_commit_index_tests.rs::git_commit_index_requests_and_answers`
- Class 3 (contract: GitVcs reaches q30): Records the supplied author and committer, skips hooks and allows an empty commit. `tests/vcs/git_vcs_commit_writes.rs::commit_index_records_the_given_author_runs_no_hook_and_allows_an_empty_commit`
- class 1 (section 5, rule 2): a hooks path in the user's global configuration runs no hook. `tests/global_hooks.rs::a_global_hooks_path_runs_no_hook_in_make_repository_stage_all_or_commit_index`

## git_move_refs
- No moves is Moved with no label check and no run. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- A refused label comes before the input checks. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- Names not full, forbidden bytes, duplicates, bad old or new ids and an impossible delete are refused with no run. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- Every moved ref's lock paths, no index; one unlimited transaction wrapped by locks_left_after, with create, update and delete lines on stdin. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- GIT_ENV_STORED, with and without the label's pair. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- Ok is Moved; an unknown exit, a signal, NotAWorkingCopy and Unavailable answer with no read-back. `git_move_refs_tests.rs::git_move_refs_requests_and_answers`
- Class 3 (contract: GitVcs reaches q52): Moves refs atomically or reports the first stale ref in request order without moving any. `tests/vcs/git_vcs_ref_writes.rs::move_refs_transaction_and_stale_order`
- Class 1 (section 8, checked on git: "the label reaches the reference-transaction hook of a ref write"): The reference-transaction hook receives the operation label, and refused label names prevent the move. `tests/vcs/git_vcs_ref_writes.rs::move_refs_operation_label`
- Class 1 (section 37, checked on git): Under Hook the reflog entry names the caller's committer. `tests/vcs/git_vcs_commit_writes.rs::hook_keeps_caller_identity_for_replay_and_ref_writes` and its child `tests/vcs/git_vcs_commit_writes.rs::child_hook_identity_reaches_replay_and_ref_writes_and_none_takes_config`
- class 1 (section 11): git removes its ref lock on SIGTERM, so a stopped move names none. `tests/vcs/git_vcs_under_locks.rs::move_refs_released_lock`
- class 1 (section 11): a new packed-refs lock is named; one present before the run is kept and not named. `tests/vcs/git_vcs_under_locks.rs::move_refs_new_and_existing_packed_locks`
- class 1 (section 11, Windows): a killed move keeps its ref lock and names it. `tests/vcs/git_vcs_under_locks.rs::move_refs_windows_names_git_lock`

## git_put_on_branch
- A refused label comes before the branch checks, with no run. `git_put_on_branch_tests.rs::git_put_on_branch_refuses_before_any_run`
- A branch not starting with refs/, or holding NUL, LF or CR, is refused with no run. `git_put_on_branch_tests.rs::git_put_on_branch_refuses_before_any_run`
- Class 3 (contract: GitVcs reaches q53): Changes only the requested working copy's HEAD and leaves its files and index unchanged. `tests/vcs/git_vcs_ref_writes.rs::put_on_branch_changes_only_the_requested_head`
- Class 1 (section 8, checked on git: "the label reaches the reference-transaction hook of a ref write"): The reference-transaction hook receives the operation label when HEAD changes branches. `tests/vcs/git_vcs_ref_writes.rs::put_on_branch_operation_label_reaches_reference_transaction_hook`

## git_commit_tree
- A tree or parent that is not a full id is refused before git runs. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- A refused author or committer name, email or date is refused before git runs. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- A message holding NUL is refused before git runs. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- Parents in order, --no-gpg-sign, the exact message on stdin, bounded, GIT_ENV_STORED. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- A given and an absent identity each handled on its own, a root commit included. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- One full commit id is the answer; an empty or malformed one is Failed. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- Git's exit code, a failed start and Unavailable kept. `git_commit_tree_tests.rs::commit_tree_requests_and_answers`
- Class 3 (contract: GitVcs reaches q54): Writes the exact commit bytes without changing refs, HEAD or the index. `tests/vcs/git_vcs_object_writes.rs::commit_tree_records_exact_object_without_moving_refs_or_index`
- Class 1 (section 27, checked on git): An absent author takes git's configured identity and commit.gpgsign=true does not sign the commit. `tests/vcs/git_vcs_object_writes.rs::commit_tree_configured_identity_and_signing`
- Class 1 (section 37, checked on git): Under Hook, None for both author and committer uses git's configured identity for both. `tests/vcs/git_vcs_commit_writes.rs::hook_keeps_caller_identity_for_replay_and_ref_writes` and its child `tests/vcs/git_vcs_commit_writes.rs::child_hook_identity_reaches_replay_and_ref_writes_and_none_takes_config`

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
- Class 1 (section 27, checked on git): Local commit.gpgsign=true produces a signed commit with a Good signature. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_local_true`
- Class 1 (section 27, checked on git): Global commit.gpgsign=true signs the commit when the local setting is absent. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_global_true`
- Class 1 (section 27, checked on git): Local commit.gpgsign=false overrides global true and leaves the commit unsigned. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_local_false_over_global`
- Class 1 (section 27, checked on git): Git accepts commit.gpgsign=yes and the signature verifies as Good. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_yes`
- Class 1 (section 27, checked on git): An invalid commit.gpgsign value returns git's boolean error without writing a commit. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_bad_boolean`
- Class 1 (section 27, checked on git): Git refuses an absent tree in the unsigned commit-tree: Failed as question 54 answers it, not SigningFailed. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_missing_tree`
- Class 1 (section 27, checked on git): A missing signing key returns SigningFailed naming user.signingkey. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_missing_key`
- Class 1 (section 27, checked on git): Without a terminal a protected key returns SigningFailed mentioning the passphrase. `tests/vcs/git_vcs_signed_commits.rs::commit_tree_passphrase_key_has_no_terminal`

## git_write_blob
- The bytes exactly, NUL and CR LF included, on stdin with --no-filters, bounded, GIT_ENV_STORED. `git_write_blob_tests.rs::write_blob_requests_and_answers`
- Empty bytes are accepted. `git_write_blob_tests.rs::write_blob_requests_and_answers`
- One full 40- or 64-digit id is the answer; a malformed or empty answer is Failed. `git_write_blob_tests.rs::write_blob_requests_and_answers`
- Git's exit code, a failed start and Unavailable kept. `git_write_blob_tests.rs::write_blob_requests_and_answers`
- Class 1 (section 14, checked on git): Stores the exact blob bytes, including empty input, without changing refs, HEAD or the index. `tests/vcs/git_vcs_object_writes.rs::write_blob_stores_exact_bytes_without_moving_refs_or_index`

## git_merge_trees
- ours, theirs, a given base or attributes_from that is not a full id is refused before git runs. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- --attr-source and the optional --merge-base in one bounded run with GIT_ENV_STORED. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- A clean merge answers the tree. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- A conflict answers the tree and the conflicted paths in order, informational fields ignored. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- A missing tree, missing conflict paths, an unterminated path and non-UTF-8 output are Failed. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- An exit with no tree, git's refusal, a failed start and Unavailable kept. `git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`
- Class 3 (contract: GitVcs reaches q55): Uses the requested merge base and attributes to merge or report conflicts without changing refs, HEAD or the index. `tests/vcs/git_vcs_tree_writes.rs::merge_trees_uses_base_and_attributes_without_touching_checkout`
- Asks one merge-tree and no lock paths. `trees/git_merge_trees_tests.rs::git_merge_trees_requests_and_answers`

## git_replay_onto
- base, onto or attributes_from that is not a full id is refused before git runs. `git_replay_onto_tests.rs::git_replay_onto_requests_and_answers`
- A tip ref not full, starting with a dash, or holding NUL or a line break is refused before git runs. `git_replay_onto_tests.rs::git_replay_onto_requests_and_answers`
- A git with no replay command is Failed with no replay run. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- --attr-source, the range, --onto and --ref-action=print when supported, in one unlimited run with GIT_ENV_STORED. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- Update lines become expected-old/new moves; no output is no moves. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- A silent exit 1 is a conflict; exit 1 with output and other exits keep the failure. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- A malformed update, short ids, no final line feed and non-UTF-8 output are Failed. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- A failed start and Unavailable kept. `replay_with_usage_tests.rs::replay_with_usage_requests_and_answers`
- Class 3 (contract: GitVcs reaches q56): Proposes a ref move to the replayed commit or reports a conflict without changing refs, HEAD or the index. `tests/vcs/git_vcs_tree_writes.rs::replay_onto_proposes_moves_or_reports_conflicts`
- Class 1 (section 37, checked on git): Under Hook replay records the caller's committer with the current date. `tests/vcs/git_vcs_commit_writes.rs::hook_keeps_caller_identity_for_replay_and_ref_writes` and its child `tests/vcs/git_vcs_commit_writes.rs::child_hook_identity_reaches_replay_and_ref_writes_and_none_takes_config`
- Asks the usage probe and one replay, and no lock paths. `replay/git_replay_onto_tests.rs::git_replay_onto_asks_no_lock_paths`
- class 1 (section 32): a replay whose merge driver runs past the stall and past the cap still answers its moves. `tests/vcs/git_vcs_replay_limits.rs::stalled_replay_answers_past_the_stall_and_past_the_cap`

## git_pack_store
- Only packed-refs' lock asked, and it wraps the maintenance run. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- A lock-paths failure stops before maintenance. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- maintenance run --task=gc, unlimited, GIT_ENV_STORED, no --auto. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- Exit 0 is Ok, a quiet skip included. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- Git's exit code, a failed start and Unavailable kept. `git_pack_store_tests.rs::pack_store_requests_and_answers`
- class 3 (contract: GitVcs reaches q70): packs loose objects and skips a held maintenance lock. `tests/vcs/git_vcs_remote_writes.rs::pack_store_packs_loose_objects_and_skips_held_maintenance_lock`

## git_files_as_tree
- A base that is not a full id and an unusable exclude are refused before any run or file call. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- Windows backslash excludes are refused before any write. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- Only an empty prefix or one line feed is the working copy's top. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- The base read into a private index with literal pathspecs. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- A partial copy marks the entries outside its cone before the add; broken sparse rules are Failed. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- A partial copy reads the private index's staged records for the marked paths before the add and writes them back after it with one update-index --index-info (BoundedWrite); a full copy and a copy with nothing outside its cone read and write none; a failed write-back is Failed before write-tree. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- Folder and exact-path excludes applied in the unlimited sparse add, without literal-pathspec mode. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- write-tree (BoundedWrite) answers the tree id; the temp folder is removed on success and on failure. `git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`
- Class 3 (contract: GitVcs reaches q57): Snapshots edited and new files with literal excludes without changing refs, HEAD or the index. `tests/vcs/git_vcs_tree_writes.rs::files_as_tree_snapshots_files_and_literal_excludes`
- Class 1 (section 5, checked on git): Applies folder and exact-path excludes while adding files, retaining excluded tracked entries from the base. `tests/vcs/git_vcs_tree_writes.rs::files_as_tree_excludes_folders_and_exact_paths_while_adding`
- Class 1 (section 5, checked on git): Treats metacharacters in excludes literally and keeps similarly named paths. `tests/vcs/git_vcs_tree_writes.rs::files_as_tree_excludes_literal_metacharacters`
- Class 1 (section 5): Keeps absent paths outside the sparse cone at their base versions while taking edits inside it. `tests/vcs/git_vcs_tree_writes.rs::files_as_tree_preserves_paths_outside_sparse_cone`
- Class 1 (section 41, checked on git): Keeps base's mode and id at every base entry outside the sparse cone, on disk or not, and takes new files outside it. `tests/vcs/git_vcs_tree_writes.rs::files_as_tree_takes_files_outside_sparse_cone`
- Class 1 (section 41, checked on git): A new file below a base file outside the cone is not taken; base's file stands. `tests/vcs/git_vcs_tree_writes.rs::files_as_tree_keeps_base_file_over_new_file_below_it_outside_cone`
- Class 1 (section 5, what git leaves on disk): Snapshots changed and untracked files without rewriting the split index or creating a shared base. `tests/vcs/git_vcs_tree_writes.rs::no_refresh_files_as_tree_split_index_writes_no_shared_base`
- Class 1 (section 5 q57): a copy with core.sparseCheckout=true and no pattern file is Failed with git's exit status and moves no ref or index. `tests/vcs/git_vcs_tree_writes.rs::files_as_tree_fails_in_sparse_copy_without_pattern_file`
- Asks only its own reads and temporary-index writes, and no lock paths. `trees/git_files_as_tree_tests.rs::git_files_as_tree_requests_and_answers`

## git_index_as_tree
- Copies the index git names; no index gives the empty tree. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- write-tree on the private unsplit index, its full id read. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- An exit with a code lists the unmerged paths from the working copy's top, once each in first-seen order. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- A malformed unmerged record is its parse failure. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- An empty or failed listing keeps write-tree's own failure. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- A signal, Unavailable, a failed wait and a malformed tree id read no unmerged paths. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- The temp folder is removed on success and on failure. `git_index_as_tree_tests.rs::git_index_as_tree_requests_and_answers`
- Class 3 (contract: GitVcs reaches q58): Reads staged contents rather than working files from both the top folder and a subfolder. `tests/vcs/git_vcs_tree_writes.rs::index_as_tree_reads_staged_not_working_copy_from_any_folder`
- Class 1 (section 5, what git leaves on disk): Returns git's staged tree without refreshing the split index or its shared base. `tests/vcs/git_vcs_tree_writes.rs::no_refresh_index_as_tree_split_index`
- Class 1 (section 5, checked on git): Reports unmerged paths relative to the working copy's top even when called from a subfolder. `tests/vcs/git_vcs_tree_writes.rs::index_as_tree_reports_unmerged_paths_from_top`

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
- Class 3 (contract: GitVcs reaches q59): Selects entries by literal path and returns the base tree when no paths are selected. `tests/vcs/git_vcs_tree_writes.rs::tree_with_paths_selects_literal_entries`
- Class 1 (section 5, checked on git): Adds and removes a path starting with a dash without treating it as an option. `tests/vcs/git_vcs_tree_writes.rs::tree_with_paths_adds_and_removes_a_leading_dash_path`

## git_tree_of_entries
- Bad paths, duplicates and overlapping entries either way are refused before any run or file call. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- Folder kinds and bad ids are refused before any run or file call. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- File, executable, link and nested-repository entries go on stdin with their exact modes and literal paths. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- No entries skips update-index and answers the empty tree. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- A missing blob keeps git's exit and words; Unavailable and a failed start pass on. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- Runs use the private unsplit index, whose folder is removed on success and on failure. `git_tree_of_entries_tests.rs::git_tree_of_entries_requests_and_answers`
- Class 1 (section 14, checked on git): Builds a Wuji record tree with evidence.json and attachments/shot.png at their supplied blob ids without changing the index. `tests/vcs/git_vcs_tree_writes.rs::tree_of_entries_wuji_record`
- Class 1 (section 14, checked on git): Git refuses an absent blob: Failed with git's exit status and the id, the index unchanged. `tests/vcs/git_vcs_tree_writes.rs::tree_of_entries_missing_blob_reports_git_failure`

## git_lineage
- Detached HEAD without trunk gives one unnamed layer at depth zero with no base or changes. `src/refs/git_lineage_tests.rs::reads_inferred_layers`
- Reads HEAD before config and local refs, comparing adjacent tips origin first. `src/refs/git_lineage_tests.rs::reads_inferred_layers`
- Stops after status outside a repository. `src/refs/git_lineage_tests.rs::reads_inferred_layers`
- On git, class 1 (spec 39): inferred and named chains agree on three origin-first layers, commits and merge bases. `tests/vcs/git_vcs_lineage.rs::lineage_three_layers`
- On git, class 1 (spec 39): A zone behind develop keeps its merge base distinct from develop's tip. `tests/vcs/git_vcs_lineage.rs::lineage_zone_behind_develop`
- On git, class 1 (spec 39): explicit parents give develop, zone and request in order. `tests/vcs/git_vcs_lineage.rs::lineage_explicit_parents`
- On git, class 1 (spec 39): Without upstreams the configured trunk precedes the request. `tests/vcs/git_vcs_lineage.rs::lineage_trunk`
- On git, class 1 (spec 39): Without parents or trunk only the request remains. `tests/vcs/git_vcs_lineage.rs::lineage_no_parents`
- On git, class 1 (spec 39): A branchless HEAD layer follows the configured trunk. `tests/vcs/git_vcs_lineage.rs::lineage_detached_with_trunk`
- On git, class 1 (spec 39): A rename yields a deletion and an addition with its blob id alongside the separate deletion. `tests/vcs/git_vcs_lineage.rs::lineage_deleted_and_renamed`
- On git, class 1 (spec 39): A lagging zone modifies the parent's newer file and deletes its parent-only path. `tests/vcs/git_vcs_lineage.rs::lineage_behind_restores_parent_content`
- On git, class 1 (spec 39): committed changes include renamed paths absent from the sparse checkout. `tests/vcs/git_vcs_lineage.rs::lineage_sparse_includes_absent_paths`
- On git, class 1 (spec 39): outside a repository both lineage reads return Flat and watch paths are empty. `tests/vcs/git_vcs_lineage.rs::lineage_outside_repository_is_flat`
- Unborn HEAD answers Failed("no commit") after one status read. `src/refs/git_lineage_tests.rs::reads_inferred_layers`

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
- Skips a local upstream naming no branch and ends the chain. `src/refs/git_lineage_chain_tests.rs::reads_candidates`

## git_layers
- Checks both full ids before running git. `src/refs/git_layers_tests.rs::compares_tips`
- Diffs tips even without a merge base and reads raw blobs. `src/refs/git_layers_tests.rs::compares_tips`

## git_lineage_along
- Refuses an empty, option or NUL name before the folder check, then a file or missing folder before checking branch names. `src/refs/git_lineage_along_tests.rs::reads_named_layers` `src/refs/lineage_folder_tests.rs::requires_folder`
- Section 39, question 93a: an unborn HEAD answers Failed("no commit") after one status read. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Rejects empty, option and NUL names before any run. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Checks all names before reading HEAD. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- A name git's check-ref-format --branch refuses is Failed("not a branch name") before HEAD is read. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Resolves local commits without config and compares to HEAD. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- Preserves failed lookup status and first stderr line. `src/refs/git_lineage_along_tests.rs::reads_named_layers`
- An empty above answers HEAD's layer alone. `src/refs/git_lineage_along_tests.rs::reads_named_layers`

## git_lineage_watch_paths
- Watches HEAD and the nearest existing branch folder for unborn HEAD. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Uses the working copy root for a subfolder. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Includes every layer’s parent, local upstream and trunk in order, using the nearest existing folder for missing refs and listing packed-refs once. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Lists HEAD watches then configs then candidate watches with packed refs and trunk deduplicated. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Uses only table lists and configs for reftable. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- Returns no watches outside a repository. `src/refs/git_lineage_watch_paths_tests.rs::watches_lineage`
- On git, class 1 (spec 39): moving any layer branch or changing parent configuration changes a watched file. `tests/vcs/git_vcs_lineage.rs::lineage_watch_paths_detects_branch_and_config_changes`
- On git, class 1 (section 39, q93b; section 18, q86: git's first commit writes the branch ref on disk): an unborn HEAD's watch paths hold HEAD's and all exist, and the first commit changes one. `tests/vcs/git_vcs_lineage.rs::lineage_watch_paths_see_first_commit_on_unborn_head`

## git_nested_repository_pins
- Reads the whole staged index with the bounded read configuration and environment, returning parsed gitlink paths and revisions. `working_copy/git_nested_repository_pins_tests.rs::nested_pins_reads_the_whole_index`
- Converts a git refusal through reply_bytes instead of returning an empty listing. `working_copy/git_nested_repository_pins_tests.rs::nested_pins_reads_the_whole_index`
- class 3 (contract: GitVcs reaches q20): lists the gitlinks from the top when asked from a subfolder. `tests/vcs/git_vcs_runner_reads.rs::nested_repository_pins_lists_gitlinks_from_the_top`

## PrivateIndex::beside
- Checks the suffixed name without following links and skips a used name before returning an unused sibling. `index/private_index/beside_tests.rs::beside_skips_a_used_suffixed_name`

## PrivateIndex drop
- Removes the private index and its lock. `index/private_index/drop_tests.rs::drop_removes_private_index_and_lock`

## git_fill_through_own_index
- Resolves the index absolutely and sends read-tree then checkout-index without a time limit, with stored objects and a private unsplit index. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- Leaves another git's index lock untouched and names it in the refusal. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- Removes its own lock after a failed rename and reports the installation failure. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- A refused checkout leaves no installed index and removes the private file and lock. `index/git_fill_through_own_index_tests.rs::fill_uses_a_private_index_and_cleans_up_on_failure`
- Class 1 (spec section 17: a copy just made by question 64 is filled whole): Installs the checked-out revision's index after writing every file. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_fills_a_copy_without_an_index`
- class 1 (sections 11 and 17): A stopped fill leaves no installed index or held working-copy locks, and a retry writes every file. `tests/vcs/git_vcs_under_locks.rs::sparse_off_repeat_after_stopped_fill_writes_every_file`

## git_sparse_off
- A missing index starts the private fill before disable and an installation failure stops the operation. `sparse/git_sparse_off_tests.rs::sparse_off_fills_before_disabling_and_stops_on_install_failure`
- Class 1 (spec section 17, question 85's tests: a cone copy) and class 3 (contract: GitVcs reaches q85): Restores excluded files, clears skip-worktree entries and disables cone checkout. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_cone`
- Runs every request from a folder below the copy's top. `sparse/git_sparse_off_tests.rs::sparse_off_disables_a_partial_copy_with_an_existing_index`
- Class 1 (spec section 17, question 85's tests): Restores excluded files and disables non-cone checkout. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_no_cone`
- Class 1 (spec section 17, question 85's tests): Preserves local edits, deletions and untracked files. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_keeps_local_changes`
- Class 1 (spec section 17, question 85's tests): Keeps a local edit to a tracked, skip-worktree file at a left-out path. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_keeps_a_local_edit_to_a_left_out_tracked_file`
- Class 1 (spec section 17, question 85's tests): Leaves a whole copy's files, index and configuration unchanged. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_leaves_a_whole_copy_unchanged`
- Class 1 (spec section 17, question 85's tests): Fills a newly made copy without an index and turns sparse checkout off. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_fills_a_copy_without_an_index`
- Class 1 (spec section 17, question 85's tests): Changes only the requested linked working copy. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_changes_only_the_linked_copy`
- Class 1 (spec section 17, question 85's tests): Repeating a completed operation leaves the result unchanged. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_second_call_leaves_the_result_unchanged`
- Class 1 (spec section 17, question 85's tests): Finishes an interrupted sparse disable. `tests/vcs/git_vcs_sparse_off.rs::sparse_off_finishes_a_stopped_run`
- class 1 (section 11): Names the index and configuration locks of a stopped linked-worktree operation. `tests/vcs/git_vcs_under_locks.rs::sparse_off_names_index_and_config_locks_linked_worktree`
- class 1 (section 17): Retries a stopped private fill from an absent index and writes every file. `tests/vcs/git_vcs_under_locks.rs::sparse_off_repeat_after_stopped_fill_writes_every_file`

## git_set_index
- Class 3 (contract: GitVcs reaches q61): Preserves sparse state and working files when replacing the index. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_replaces_index_preserves_files_and_sparse_state`
- Class 1 (spec section 5, question 61: a partial copy keeps its skip-worktree bits; an outside entry whose file is absent is marked): Resets a partial copy's index while preserving an unstaged edit and its cone. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_reset_preserves_unstaged_edit_and_cone`
- Class 1 (spec section 5, question 61's "A test:"): Marks only absent outside-cone entries, preserving present files and their bytes from the top or a subfolder, including a sparse index. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_marks_only_absent_entries_outside_the_cone`
- Class 1 (git's behaviour on disk, designer #2937; section 5 q61): Treats an outside-cone entry beneath a regular file as absent without changing the obstructing file. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_marks_an_entry_under_a_file_outside_the_cone`
- Class 1 (spec section 5, question 61, checked on git 2.56: --reset keeps an unstaged edit): Sets a full copy's index and keeps an unstaged edit in the file. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_reset_preserves_unstaged_edit_in_full_copy`
- Class 1 (spec section 5, question 61, checked on git 2.56: --reset sets an unmerged index): Sets an unmerged index without touching the file. `tests/vcs/git_vcs_working_copy_writes.rs::set_index_reset_resolves_unmerged_index_without_touching_file`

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

## GitVcs and GitVcsUnder (the Vcs contract)
- class 3 (contract: GitVcsUnder under the default control answers every VcsReads question as GitVcs does). `tests/vcs/git_vcs_capability_answers.rs::reads_answers`
- class 3 (contract: GitVcs and GitVcsUnder answer every VcsWrites method with something other than the default Unavailable). `tests/vcs/git_vcs_capability_answers.rs::writes_answers`
- class 3 (contract: the same for every VcsWorkingCopies method). `tests/vcs/git_vcs_capability_answers.rs::working_copies_answer`
- class 3 (contract: the same for every VcsRemotes method). `tests/vcs/git_vcs_capability_answers.rs::remotes_answer`
- class 3 (contract: the same for every VcsHooks method). `tests/vcs/git_vcs_capability_answers.rs::hooks_answer`
- class 3 (contract: GitVcsUnder answers GitVcs's own release_tags and hooks_dir). `tests/vcs/git_vcs_capability_answers.rs::own_methods_answer`

## GitVcs::release_tags (release_tags_reply)
- On git, class 3 (contract: GitVcs reaches release_tags): lists origin's tag ids and full names in order. `tests/vcs/git_vcs_release_tags.rs::release_tags_lists_the_remotes_tags`
- On git, class 3 (contract: GitVcs reaches release_tags): missing origin returns Failed with status 128 and git's first error line. `tests/vcs/git_vcs_release_tags.rs::release_tags_without_an_origin_is_failed_with_gits_status_and_first_line`
- On git, class 1 (spec 26): outside a repository git's origin failure retains status 128 and the first error line. `tests/vcs/git_vcs_release_tags.rs::release_tags_outside_a_repository_is_gits_remote_failure`

## GitVcs::hooks_dir
- On git, class 3 (contract: GitVcs reaches hooks_dir): returns the shared hooks directory across worktrees unless core.hooksPath overrides it. `tests/vcs/git_vcs_worktrees.rs::hooks_dir_is_the_shared_hooks_folder_or_core_hooks_path`
