//! Integration tests of `GitVcs` against real git in temporary repositories: revision contents, tracked entries,
//! working copies, build and runner reads and writes, refs, remotes, commits and history, hooks and release tags,
//! tree entries, hooks folders, message trailers, disk usage, listing sizes, ref writes, object writes, tree writes,
//! working-copy writes, remote writes and packing, commit signatures, failures naming git's args and signal,
//! the git-process cap and the system's version.
//! Every capability trait's methods are answered by GitVcs, not the trait default.
//! Stored-object reads ignore replace refs; sparse indexes, patterns and sparse off, tracked paths, ignore roles, folder ignored
//! files and folder ignored folders, worktree links, HEAD watch paths, file kind settings, config origins and stored-mode
//! diffs are covered.
//! Stored history, untouched indexes and the git 2.46.0 floor are exercised with real repositories.
//! `own_repository` and `mid_rewrite` are tested in the library, as is the crate-private git spawn.
//! `revision`'s answers in and outside a working copy and for a missing folder run in first_question_example.
//! Missing paths and paths that are not folders are covered in git_vcs_missing_folder; git start failures in
//! git_vcs_start_failure.

mod first_question_example;
mod git_fixture;
mod git_vcs_broken_gitfile;
mod git_vcs_build_reads;
mod git_vcs_capability_answers;
mod git_vcs_changes;
mod git_vcs_commit_reads;
mod git_vcs_commit_signature;
mod git_vcs_commit_writes;
mod git_vcs_config_origin;
mod git_vcs_failure_signal;
mod git_vcs_file_at_revision;
mod git_vcs_file_bytes;
mod git_vcs_file_kind_settings;
mod git_vcs_folder_ignored_files;
mod git_vcs_folder_ignored_folders;
mod git_vcs_head_watch_paths;
mod git_vcs_history;
mod git_vcs_ignore_rule_files_by_role;
mod git_vcs_index_entries;
mod git_vcs_is_sparse;
mod git_vcs_listing;
mod git_vcs_missing_folder;
mod git_vcs_object_writes;
mod git_vcs_process_cap;
mod git_vcs_ref_writes;
mod git_vcs_refs;
mod git_vcs_release_tags;
mod git_vcs_remote_writes;
mod git_vcs_remotes;
mod git_vcs_revision_contents;
mod git_vcs_runner_reads;
mod git_vcs_runner_writes;
mod git_vcs_signed_commits;
mod git_vcs_skip_worktree;
mod git_vcs_sparse_leaves_out;
mod git_vcs_sparse_off;
#[cfg(unix)]
mod git_vcs_start_failure;
mod git_vcs_stored_history;
mod git_vcs_stored_objects;
mod git_vcs_reads_leave_index;
mod git_vcs_floor;
mod git_vcs_tracked_entries;
mod git_vcs_tracks_path;
mod git_vcs_tree_and_misc_reads;
mod git_vcs_tree_writes;
mod git_vcs_uncommitted_diff_as_stored;
mod git_vcs_uncommitted_paths;
mod git_vcs_under;
mod git_vcs_under_locks;
mod git_vcs_working_copy_at;
mod git_vcs_working_copy_reads;
mod git_vcs_working_copy_writes;
mod git_vcs_worktree_link;
mod git_vcs_worktrees;
mod test_repo;
