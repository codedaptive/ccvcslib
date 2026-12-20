mod git_slot;
mod git_slot_folder_usable;
#[cfg(unix)]
mod is_private_slot_folder;
mod git_slot_held;
mod git_slot_wait;
mod in_process_place;
mod in_process_place_drop;
mod open_slot_file;
mod take_git_slot;
mod take_in_process_place;
mod try_slot_file;
#[cfg(test)]
mod in_process_place_drop_tests;
#[cfg(all(test, unix))]
mod is_private_slot_folder_tests;
#[cfg(test)]
mod git_slot_wait_tests;
#[cfg(test)]
#[path = "take_git_slot_tests.rs"]
mod take_git_slot_integration;

pub(crate) use git_slot::GitSlot;
pub(crate) use git_slot_folder_usable::git_slot_folder_usable;
pub(crate) use git_slot_held::GitSlotHeld;
pub(crate) use git_slot_wait::git_slot_wait;
pub(crate) use in_process_place::InProcessPlace;
#[cfg(unix)]
pub(crate) use is_private_slot_folder::is_private_slot_folder;
pub(crate) use open_slot_file::open_slot_file;
pub(crate) use take_git_slot::take_git_slot;
pub(crate) use take_in_process_place::take_in_process_place;
pub(crate) use try_slot_file::try_slot_file;
