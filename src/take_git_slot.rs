//! `take_git_slot`: the slot a git about to start holds while it runs, under the cap on git processes.
//!
//! No sibling unit tests: it takes real locks on real files and reads the process's environment, which a unit test
//! may not; what an inherited token means is `read_git_slot_token`'s, tested in `src/read_git_slot_token_tests.rs`,
//! and its ZITs are `the_cap_holds_at_n_across_processes`, `a_hook_inside_a_write_asks_a_question_without_waiting`,
//! `two_hook_questions_share_the_nested_slot_one_at_a_time`, `an_unusable_slot_folder_runs_the_call_in_the_in_process_limit`
//! and `hook_inherits_in_process_limit_without_taking_slot_files` in `tests/vcs/git_vcs_process_cap.rs`, and
//! `take_git_slot_integration`'s `deadline_while_all_slots_are_held_starts_no_git`,
//! `an_unarmed_call_frees_its_slot_while_a_hook_child_holds_the_pipe`, `a_stopped_call_frees_its_slot` and
//! `an_armed_call_keeps_its_slot_until_its_readers_end` in `src/take_git_slot_tests.rs`.

use super::call_scope::CallScope;
use super::git_group::GitGroup;
use super::git_slot::GitSlot;
use super::git_slot_count::git_slot_count;
use super::git_slot_folder_usable::git_slot_folder_usable;
use super::git_slot_held::GitSlotHeld;
use super::git_slot_order::git_slot_order;
use super::git_slot_token::GitSlotToken;
use super::git_slot_var::GIT_SLOT_VAR;
use super::git_slot_wait::git_slot_wait;
use super::read_git_slot_token::read_git_slot_token;
use super::slot_try::SlotTry;
use super::take_in_process_place::take_in_process_place;
use super::try_slot_file::try_slot_file;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The inherited token, the usable slot folder and N, read once per process, so every git it starts takes its slot
/// the same way.
static SETUP: OnceLock<(GitSlotToken, Option<PathBuf>, usize)> = OnceLock::new();

/// A slot for one git, as the token this process inherited says (`read_git_slot_token`). With none (`Fresh`), each
/// slot file in `git_slot_order`'s order is tried once without waiting and the first free one is held; when all are
/// held, the first in that order is waited for (`git_slot_wait`). With a slot's path (`Nested`), the nested file one
/// level below it is held, waited for while another process of the same parent holds it. A process waits only on a
/// lock one level below every lock its ancestors hold, so no wait can close a loop. The git then runs in an in-process
/// place (`take_in_process_place`: N places, 1 when a token was inherited) when the token says so, when the folder is
/// unusable (`git_slot_folder_usable`), or when the slot file cannot be opened, is not the user's own or cannot be
/// locked, before or during the wait: the cap must never be why a question gets no answer, and no git runs uncapped.
/// The slot's `GitGroup` is the git's own only when no token was inherited and the call armed on this thread has a
/// deadline or a handle (`CallScope::armed`): a hook's own questions stay in the parent git's group, so the parent's
/// stop reaches them. Its `session` is false here; `git_spawn_sets` sets it for the signing run. None only when the call is stopped (`CallScope::check`) during the wait (`git_slot_wait`).
pub(crate) fn take_git_slot() -> Option<GitSlot> {
    let (token, folder, count) = SETUP.get_or_init(|| {
        let folder = git_slot_folder_usable();
        let token = read_git_slot_token(std::env::var_os(GIT_SLOT_VAR).as_deref(), folder.as_deref());
        (token, folder, git_slot_count(std::thread::available_parallelism().ok()))
    });
    let file = match (token, folder) {
        (GitSlotToken::Fresh, Some(folder)) => take_fresh(folder, *count),
        (GitSlotToken::Nested(path), _) => wait_file(path.clone()),
        (GitSlotToken::Fresh, None) | (GitSlotToken::InProcess, _) => SlotTry::Unusable,
    };
    let own = *token == GitSlotToken::Fresh && CallScope::armed();
    match file {
        SlotTry::Took((file, path)) => Some(GitSlot {
            held: GitSlotHeld::File(file),
            token: path.into_os_string(),
            group: GitGroup::new(own),
        }),
        SlotTry::Busy => None,
        SlotTry::Unusable => take_in_process_place(if *token == GitSlotToken::Fresh { *count } else { 1 }, own),
    }
}

/// One of the N slot files in `folder`: each tried once in `git_slot_order`'s order, then the first waited for.
fn take_fresh(folder: &Path, count: usize) -> SlotTry<(File, PathBuf)> {
    let order = git_slot_order(std::process::id(), count);
    for &index in &order {
        let path = folder.join(format!("slot-{index}"));
        match try_slot_file(&path) {
            SlotTry::Took(file) => return SlotTry::Took((file, path)),
            SlotTry::Busy => {}
            SlotTry::Unusable => return SlotTry::Unusable,
        }
    }
    match order.first() {
        Some(index) => wait_file(folder.join(format!("slot-{index}"))),
        None => SlotTry::Unusable,
    }
}

/// The slot file at `path`, tried until it is held or found unusable (`git_slot_wait`), with its path.
fn wait_file(path: PathBuf) -> SlotTry<(File, PathBuf)> {
    match git_slot_wait(|| try_slot_file(&path)) {
        SlotTry::Took(file) => SlotTry::Took((file, path)),
        SlotTry::Busy => SlotTry::Busy,
        SlotTry::Unusable => SlotTry::Unusable,
    }
}
