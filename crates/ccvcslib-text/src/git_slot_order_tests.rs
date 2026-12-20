// codechi:test zut
use super::git_slot_order::git_slot_order;

#[test]
fn every_slot_once_from_the_pid_wrapping_and_none_for_no_slots() {
    let rows: [(u32, usize, &[usize]); 5] = [
        (0, 4, &[0, 1, 2, 3]),
        (5, 4, &[1, 2, 3, 0]),
        (7, 1, &[0]),
        (13, 8, &[5, 6, 7, 0, 1, 2, 3, 4]),
        (3, 0, &[]),
    ];
    for (pid, count, expected) in rows {
        assert_eq!(git_slot_order(pid, count), expected, "{pid} {count}");
    }
}
