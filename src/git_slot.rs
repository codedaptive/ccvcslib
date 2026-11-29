//! `GitSlot`: the slot one git process holds under the cap on git processes, or none.
//!
//! No sibling unit tests: it is plain data whose only behaviour is the lock its file carries, which only real files and
//! processes show; its ZITs are `the_cap_holds_at_n_across_processes` and
//! `a_hook_inside_a_write_asks_a_question_without_waiting` in `tests/vcs/git_vcs_process_cap.rs`.

/// One git's slot: `held` is the slot file, open and exclusively locked, or None when the git runs without a slot
/// (`take_git_slot` says when; `git_hook_run` never holds one). Dropping it closes the file, and closing the file drops the lock, which frees the slot.
pub(crate) struct GitSlot {
    #[expect(dead_code, reason = "the file is held only for its lock, which dropping it frees; it is never read")]
    pub(crate) held: Option<std::fs::File>,
}
