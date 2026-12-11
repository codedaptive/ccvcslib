//! `GitVcs`: the `Vcs` of a git working copy.

use super::GitEnvPolicy;

/// The `Vcs` that runs git (`GitVcsUnder` forwards to it): each question but `own_repository` and `mid_rewrite` (file
/// system reads) makes git calls unless given nothing (`track_paths_with_kinds`, `stored_contents`,
/// `bytes_only_reached_by`, `move_refs`, `push_refs`, `push_refs_atomic`), counted per
/// question in the header of `lib.rs` (through `git_run`, `git_run_unlimited`, `git_run_with_input`
/// or `git_run_counted`), under `policy`, which
/// every call passes on (the worktree hook uses Hook, everything else Lifecycle). Its own methods off the trait
/// (`release_tags` one call, `hooks_dir` two) make the calls named. Each call runs the command of the call it reproduces
/// (the fork's, where the fork has one) with that call's output handling; the one spawn, `git_spawn` (through `git_spawn_sets`, which takes the call's slot, `take_git_slot`), and the two
/// runs over it, `git_run_output` and `git_run_counted` (the one `listing_size` runs), set the environment
/// (`git_command`) and the wait (`git_wait`) under them all; the signing run of questions 90 and 91,
/// `git_run_signing`, starts through `git_spawn_sets` too, in a group of its own (section 27).
/// Reads are bounded (10 s stuck, 60 s in all, `git_limit_bounds`), except `remote_refs`' network read, `stored_contents`' read and the build
/// id's two (named last); the calls
/// that copy or write a working copy (`make_working_copy_at`, `copy_repository_at`, `track_paths_with_kinds`,
/// `make_repository`, `record_nested_repository`) run their copy or write with no time limit (the top-level read
/// inside the first two and the prefix read inside `track_paths_with_kinds` stay bounded), as do the build id's reads
/// `working_tree_diff` and `untracked_entries`, every run of the working-copy writes 61 to 67 (`set_index` to
/// `remove_working_copy`) and 85 (`sparse_off`) but an armed call's lock-path `rev-parse` read and 85's reads (the index path, the sparse
/// setting and the whole-copy `ls-files` of `git_is_sparse`), the network writes `fetch_ref`, `push_refs` and
/// `push_refs_atomic`, `pack_store`'s packing, and the ref writes of `move_refs` and `put_on_branch` (their lock-path
/// and ref reads stay bounded).
#[derive(Debug, Clone, Copy)]
pub struct GitVcs {
    pub policy: GitEnvPolicy,
}
