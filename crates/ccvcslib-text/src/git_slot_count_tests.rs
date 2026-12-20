// codechi:test zut
use super::git_slot_count::git_slot_count;
use std::num::NonZeroUsize;

#[test]
fn the_count_is_the_cpus_up_to_eight_and_eight_when_unread() {
    let rows = [(Some(1), 1), (Some(4), 4), (Some(8), 8), (Some(64), 8), (None, 8)];
    for (cpus, expected) in rows {
        assert_eq!(git_slot_count(cpus.and_then(NonZeroUsize::new)), expected, "{cpus:?}");
    }
}
