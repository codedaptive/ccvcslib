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
#[derive(Debug, Clone, Copy)]
pub struct GitVcs {
    pub policy: GitEnvPolicy,
}
