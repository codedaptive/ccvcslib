//! `git_slot_order`: the order in which one process tries the slots.

/// Every slot index below `count` once, starting at `pid % count` and wrapping round, so processes start at different
/// slots and spread out rather than all contending for slot 0. Empty when `count` is 0.
pub(crate) fn git_slot_order(pid: u32, count: usize) -> Vec<usize> {
    if count == 0 {
        return Vec::new();
    }
    let start = pid as usize % count;
    (0..count).map(|offset| (start + offset) % count).collect()
}
