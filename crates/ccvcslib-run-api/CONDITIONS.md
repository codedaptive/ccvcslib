## GitRequest::new
- Carries the folder, args, policy, env pairs, stdin and limit as given, with no control. `git_request/new_tests.rs::new_carries_each_field_and_no_control`

## ObjectHeadsCut::new
- Accepts zero through u64::MAX and holds nothing before the first push. `object_heads_cut/new_tests.rs::fresh_cut_holds_nothing`, `object_heads_cut/push_tests.rs::batch_frames`

## ObjectHeadsCut::push
- Holds at most 16 bytes after every push of a 100000-byte body with a 16-byte limit. `object_heads_cut/held_tests.rs::large_body_stays_bounded`
- Keeps at most the requested bytes and drains the rest, including the trailer. `object_heads_cut/push_tests.rs::batch_frames`
- Accepts a 1024-byte header and fails immediately at 1025 pending bytes. `object_heads_cut/push_tests.rs::batch_frames`
- Rejects missing objects. `object_heads_cut/push_tests.rs::batch_frames`
- Rejects invalid UTF-8 headers. `object_heads_cut/push_tests.rs::batch_frames`
- Rejects missing, empty or extra fields. `object_heads_cut/push_tests.rs::batch_frames`
- Rejects signed or overflowing sizes. `object_heads_cut/push_tests.rs::batch_frames`
- Rejects a non-newline trailer. `object_heads_cut/push_tests.rs::batch_frames`
- Preserves binary heads across every split and single-byte pushes. `object_heads_cut/push_tests.rs::every_byte_boundary`

## ObjectHeadsCut::finish
- Returns heads in order, including empty and repeated objects. `object_heads_cut/push_tests.rs::batch_frames`
- Rejects an unfinished header. `object_heads_cut/finish_tests.rs::finish_rejects_incomplete_stream`
- Rejects an unfinished body even after the head is complete. `object_heads_cut/finish_tests.rs::finish_rejects_incomplete_stream`
- Rejects a missing trailer. `object_heads_cut/finish_tests.rs::finish_rejects_incomplete_stream`

## GitRun::object_heads
- Records the batch arguments, stdin, unlimited run limit and byte cap. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- longer: Keeps only the head. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- shorter: Keeps the entire object. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- exact: Keeps every byte including the final content newline. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- empty: Returns one empty head. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- zero: Returns an empty head per id. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- missing: Fails even with a zero cap. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- repeat: Returns both heads. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- overlong: Fails on more than 1024 pending header bytes. `git_run_contract_tests.rs::scripted_git_run_meets_contract`

## ScriptedGitRun::object_heads
- Records an errored batch and consumes only its answer. `scripted_git_run_tests.rs::batch_error_consumes_one_answer_and_records_the_call`
- Panics naming the method for a wrong answer kind. `scripted_git_run_tests.rs::object_heads_requires_batch`

## GitRun::reply
- deadline: Records the version Reply request with control present and returns scripted DeadlinePassed with no locks. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- cancel: Records the version Reply request with control present and returns scripted Cancelled with no locks. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- stall limit: Records the bounded stall Reply request and returns scripted Unavailable. `git_run_contract_tests.rs::scripted_git_run_meets_contract`

## GitRun::output
- stdin and stdout bytes: Records the Output request with NUL, invalid UTF-8 and the final newline in stdin and returns the scripted echo with empty stderr. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- fatal exit and stderr bytes: Records the rev-parse Output request and returns scripted exit 128 with the fatal diagnostic and empty stdout. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- environment set: Records the config Output request with the environment pairs in order and returns the scripted value. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- environment removed: Records the config Output request with GIT_CONFIG_COUNT removed after it was set and returns scripted exit 1 with empty streams. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- start failure: Records the oversized Output request and returns scripted Failed with the git startup diagnostic. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- start failure: Records the oversized argument and returns it in the scripted failure. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- start failure: Records the oversized Output request and returns a scripted failure without exit status or signal. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- start failure: Records the oversized Output request and returns a scripted failure with OS error 7 on Unix. `git_run_contract_tests.rs::scripted_git_run_meets_contract`

## GitRun::armed
- unarmed: Records Armed and answers false with default control. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- armed: Records Armed and answers true with a deadline. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- Consumes the armed answer between lock discovery and lock watching. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## GitRun::locks_left_after
- no locks left: Records the watched path and returns the closure's value with no paths. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- lock left: Records the watched path and returns it with the closure's value. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- A nested reply supplies the closure's value alongside the scripted locks. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## GitRun::program
- program: Records Program and answers an absolute path with file stem git. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- Returns the scripted relative path unchanged. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## GitRunFixture::under
- Runs the check with the supplied control and returns the locks noted in that scope. `git_run_tests.rs::real_git_run_meets_contract`

## GitRunFixture::leave_lock
- Creates the watched lock and stops the call before the closure returns. `git_run_tests.rs::real_git_run_meets_contract`

## git_run_contract
- Checks each recorded method and request against what was sent and checks the scripted answer returned. `git_run_contract_tests.rs::scripted_git_run_meets_contract`
- Checks the real GitRun implementation against the same rows. `git_run_tests.rs::real_git_run_meets_contract`

## GitRunFixture::cwd
- Supplies a working directory where the echo alias can run. `git_run_tests.rs::real_git_run_meets_contract`

## GitRunFixture::runner
- Supplies a runner that records the Output requests as sent and returns their scripted answers in order. `git_run_contract_tests.rs::scripted_git_run_meets_contract`

## GitRunFixture::short_bounds
- Runs the stall row with shortened bounds. `git_run_tests.rs::real_git_run_meets_contract`

## GitFiles::read_bytes
- file bytes: Returns NUL, invalid UTF-8 and the final newline unchanged. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- missing read: Returns NotFound for an absent file. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- refused read: Returns PermissionDenied on Unix when the fixture can deny access. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, reads a file through a linked parent folder and a chain of links. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, `..` after a link leaves the link's target folder, not the lexical parent; `..` after a file returns NotADirectory and after a missing folder NotFound. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, resolves a path that expands the same link sixteen times. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::read_dir
- folder entries: Returns the three child paths regardless of enumeration order. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, lists a folder through a linked parent, naming entries under the path asked. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::kind
- file: Identifies a regular file without following links. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- folder: Identifies a directory with following enabled. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- missing: Returns NotFound for an absent path. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- under a file: A Unix no-follow lookup below a regular file returns NotADirectory. `git_files_contract_tests.rs::scripted_git_files_meets_contract` `git_files_tests.rs::real_git_files_meets_contract`
- link: Identifies a Unix symlink without following it. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- link target: Identifies the file behind a followed Unix symlink. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, identifies a file and a folder through a linked parent folder. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::exists
- missing exists: Returns false for an absent path. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- file exists: Returns true for a regular file. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, answers through a linked parent folder. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::home
- home: Some returns the supplied home path. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- home: None returns no path. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::write
- Preserves binary bytes and the final newline. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A missing parent returns NotFound. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, writes through a linked parent folder into the link's target and lists the file there. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::copy
- Copies all four bytes and returns four. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A missing source returns NotFound. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, a missing source returns NotFound even when the destination is under a file. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::rename
- Moves the bytes and removes the source. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A missing source returns NotFound. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, moves a file between linked parent folders and updates both target listings. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::create_new
- Creates an empty file. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A second creation returns AlreadyExists. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::remove_file
- Removes the file. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A second removal returns NotFound. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, removes the file behind a linked parent folder and its listing entry. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::create_dir
- Creates a path of folder kind. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A second creation returns AlreadyExists. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, creates the folder inside a linked parent's target and lists it there. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::remove_dir_all
- Removes the folder and its child. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A second removal returns NotFound. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, removes a folder through a linked parent folder. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::fresh_name

- Returns an unused name under the requested folder with the given stem and skips it once created. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- On Unix, under a linked parent folder, skips a name already taken in the link's target. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::temp_dir
- Returns the fixture's temporary directory. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::absolute
- Resolves a relative path against the working directory. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- An empty path returns InvalidInput. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFiles::canonical
- Resolves a link to its target under the scripted working directory on Unix. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- Resolves a link in a parent folder, and a chain of links, on Unix. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- A missing path returns NotFound. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## RunFolder::make
- Creates a fresh ccvcslib-run directory under the temporary folder. `run_folder_tests.rs::run_folder_creates_and_removes_a_fresh_directory`
- A missing temporary folder returns Failed. `run_folder_tests.rs::run_folder_creates_and_removes_a_fresh_directory`

## RunFolder::path
- Returns the path of the created directory. `run_folder_tests.rs::run_folder_creates_and_removes_a_fresh_directory`

## RunFolder::drop
- Removes the directory only after successful creation. `run_folder_tests.rs::run_folder_creates_and_removes_a_fresh_directory`

## git_files_contract
- Checks the scripted GitFiles implementation against the shared rows. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- Checks the real GitFiles implementation against the same rows. `git_files_tests.rs::real_git_files_meets_contract`

## GitFilesFixture::root
- Locates the directory containing the file and folder rows. `git_files_tests.rs::real_git_files_meets_contract`

## GitFilesFixture::files
- Provides the file, folder and link entries used by the suite. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFilesFixture::temp_dir
- Supplies the expected temporary directory. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFilesFixture::cwd
- Supplies the base for relative paths. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFilesFixture::can_refuse
- Enables the refused read row on Unix. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitFilesFixture::with_home
- Supplies a home path for the set row. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- Supplies no path for the unset row. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## GitRun::counted
- Returns the scripted stdout byte count. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## GitRun::signing
- Returns the signing reply in sequence. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## GitRun::hook
- Returns the scripted hook exit status. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## GitRun::no_config
- Returns the configuration-free reply in sequence. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## GitRun::lock_paths
- Returns the scripted index lock path. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## ScriptedGitRun::new
- Queues answers in order across different methods. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## ScriptedGitRun::asked
- Records all ten methods and the nested reply in call order. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`
- Consumes the lock answer before a nested reply and records the watched paths. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`
- Preserves command arguments. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`
- Preserves the lock request directory. `scripted_git_run_tests.rs::asked_records_each_method_and_request_in_answer_order`

## ScriptedGitRun::signing
- Names signing in the panic for a lock-path answer. `scripted_git_run_tests.rs::wrong_answer_kind_names_the_method`

## ScriptedGitRun::hook
- Names hook in the panic for an exhausted script. `scripted_git_run_tests.rs::missing_answer_names_the_method`

## ScriptedGitFiles::new
- Makes the supplied path entries available. `git_files_contract_tests.rs::scripted_git_files_meets_contract`
- Uses the optional home path. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## ScriptedGitFiles::with_temp_dir
- Overrides the temporary directory returned by temp_dir. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## ScriptedGitFiles::with_cwd
- Overrides the working directory used by absolute. `git_files_contract_tests.rs::scripted_git_files_meets_contract`

## ScriptedGitFiles::asked
- Records typed calls, repeated and missing paths, and home in request order. `scripted_git_files_tests.rs::asked_records_only_requested_paths_in_order`
- Omits implicit link target lookups. `scripted_git_files_tests.rs::asked_records_only_requested_paths_in_order`
- Records writes, refused writes and removes, and folder renames with their reads in call order. `scripted_git_files_tests.rs::scripted_tree_updates_and_records_operations`

## ScriptedGitFiles::write
- Lists a new file once in its parent directory. `scripted_git_files_tests.rs::scripted_tree_updates_and_records_operations`
- Returns the refused path's error kind. `scripted_git_files_tests.rs::scripted_tree_updates_and_records_operations`
- Returns an unreachable path's error kind. `scripted_git_files_tests.rs::unreachable_rejects_changes`

## ScriptedGitFiles::remove_file
- Returns the refused path's error kind. `scripted_git_files_tests.rs::scripted_tree_updates_and_records_operations`
- Returns an unreachable path's error kind. `scripted_git_files_tests.rs::unreachable_rejects_changes`

## ScriptedGitFiles::rename
- Returns the scripted error kind for an unreachable source or destination. `scripted_git_files_tests.rs::unreachable_rejects_changes`
- Moves a folder's descendants to the new path. `scripted_git_files_tests.rs::scripted_tree_updates_and_records_operations`

## ScriptedGitFiles::fresh_name
- Consecutive fresh names advance even when neither file has been created. `scripted_git_files_tests.rs::fresh_name_advances_without_creating_files`

## ScriptedGitFiles::read_bytes
- Other is not a file; an unreachable path returns its scripted error kind. `scripted_git_files_tests.rs::reads_and_presence_distinguish_other_from_unreachable`

## ScriptedGitFiles::read_dir
- Other is not a folder; an unreachable path returns its scripted error kind. `scripted_git_files_tests.rs::reads_and_presence_distinguish_other_from_unreachable`

## ScriptedGitFiles::exists
- Other exists; an unreachable path does not report presence. `scripted_git_files_tests.rs::reads_and_presence_distinguish_other_from_unreachable`

## ScriptedGitFiles::kind
- Other has kind Other both directly and through a followed link. `scripted_git_files_tests.rs::kind_distinguishes_links_targets_and_refused_files`
- An unreachable path returns its scripted error kind with or without following links. `scripted_git_files_tests.rs::kind_distinguishes_links_targets_and_refused_files`
- A refused file still has file kind. `scripted_git_files_tests.rs::kind_distinguishes_links_targets_and_refused_files`
- A link to a refused file resolves to file kind. `scripted_git_files_tests.rs::kind_distinguishes_links_targets_and_refused_files`
- An unfollowed broken link has link kind. `scripted_git_files_tests.rs::kind_distinguishes_links_targets_and_refused_files`
- Following a broken link returns NotFound. `scripted_git_files_tests.rs::kind_distinguishes_links_targets_and_refused_files`
- A missing path returns NotFound without following links. `scripted_git_files_tests.rs::kind_distinguishes_links_targets_and_refused_files`

## scripted_output
- Preserves exit codes 0, 1, 42, 128 and 255. `scripted_output_tests.rs::scripted_output_preserves_code_and_both_streams`
- Preserves binary stdout. `scripted_output_tests.rs::scripted_output_preserves_code_and_both_streams`
- Preserves stderr including its newline. `scripted_output_tests.rs::scripted_output_preserves_code_and_both_streams`

## reply_bytes
- Returns successful output byte for byte. `reply_bytes_tests.rs::a_success_is_its_bytes_untouched`
- Preserves Unavailable. `reply_bytes_tests.rs::failures_use_error_mapping`
- Maps a not-a-repository exit 128 to NotAWorkingCopy. `reply_bytes_tests.rs::failures_use_error_mapping`
- Returns trimmed stderr with status 2 for an ordinary failure. `reply_bytes_tests.rs::failures_use_error_mapping`

## reply_text
- Replaces invalid UTF-8. `reply_text_tests.rs::unit_a_success_is_lossy_utf8_without_trimming`
- Keeps surrounding whitespace. `reply_text_tests.rs::unit_a_success_is_lossy_utf8_without_trimming`
- Preserves Unavailable. `reply_text_tests.rs::unit_a_failures_use_error_mapping`
- Maps a not-a-repository exit 128 to NotAWorkingCopy. `reply_text_tests.rs::unit_a_failures_use_error_mapping`
- Returns trimmed stderr with status 2 for an ordinary failure. `reply_text_tests.rs::unit_a_failures_use_error_mapping`

## reply_line
- Preserves Unavailable. `reply_line_tests.rs::a_failed_reply_keeps_its_error`
- Maps a not-a-repository exit 128 to NotAWorkingCopy. `reply_line_tests.rs::a_failed_reply_keeps_its_error`
- Trims surrounding whitespace. `reply_line_tests.rs::a_one_line_answer_is_trimmed`
- Rejects empty and whitespace-only answers. `reply_line_tests.rs::a_blank_answer_is_an_empty_answer_failure`

## reply_error
- Recognizes git's no-working-copy diagnostic at status 128, either 'not a git repository' or 'gitfile does not point to a valid repository', regardless of case. `reply_error_tests.rs::unit_a_status_128_no_working_copy_is_case_insensitive`
- Either diagnostic at status 1, or without a status, remains a failure with its message trimmed. `reply_error_tests.rs::unit_a_other_exits_are_trimmed_failures_carrying_the_status`
- Other status 128 diagnostics retain their status and trimmed message. `reply_error_tests.rs::unit_a_other_exits_are_trimmed_failures_carrying_the_status`
- A signal termination retains the signal and arguments without an exit code. `reply_error_tests.rs::unit_a_other_exits_are_trimmed_failures_carrying_the_status`
- Keeps a failure without inventing an exit code. `reply_error_tests.rs::a_failed_reply_preserves_the_failure_without_an_exit_code`
- Preserves Unavailable. `reply_error_tests.rs::unit_a_unavailable_and_not_a_working_copy_are_preserved`
- Preserves NotAWorkingCopy. `reply_error_tests.rs::unit_a_unavailable_and_not_a_working_copy_are_preserved`
- Maps an empty successful reply to an empty answer failure. `reply_error_tests.rs::unit_a_success_used_as_error_means_empty_answer`

## stderr_means_no_working_copy
- Matches 'not a git repository' and 'gitfile does not point to a valid repository' in any case; rejects other git diagnostics, including 'does not appear to be a git repository', and empty text. `stderr_means_no_working_copy_tests.rs::stderr_means_no_working_copy_matches_both_diagnostics_case_insensitively`

## reply_utf8_line
- Rejects invalid UTF-8. `reply_utf8_line_tests.rs::an_answer_that_is_not_utf8_is_a_failure`
- Strips only the last of consecutive line feeds. `reply_utf8_line_tests.rs::only_one_trailing_line_feed_is_stripped`
- Accepts a line without a line feed. `reply_utf8_line_tests.rs::only_one_trailing_line_feed_is_stripped`
- Keeps spaces even when they are the entire answer. `reply_utf8_line_tests.rs::only_one_trailing_line_feed_is_stripped`
- Rejects a lone line feed. `reply_utf8_line_tests.rs::only_one_trailing_line_feed_is_stripped`
- Maps the repository diagnostic at status 128 to NotAWorkingCopy. `reply_utf8_line_tests.rs::outside_a_repository_is_not_a_working_copy`
- Returns trimmed stderr with exit status 1. `reply_utf8_line_tests.rs::another_exit_is_failed_with_stderr_trimmed`
- Preserves Unavailable. `reply_utf8_line_tests.rs::an_unavailable_git_stays_unavailable`
