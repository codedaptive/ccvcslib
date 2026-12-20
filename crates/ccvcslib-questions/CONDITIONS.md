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
