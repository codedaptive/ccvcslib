// codechi:test zut
use super::try_take_place::try_take_place;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn try_take_place_takes_only_below_capacity() {
    // (row, places taken before, capacity, answer, places taken after)
    let rows = [
        ("the one place free", 0, 1, true, 1),
        ("the one place taken", 1, 1, false, 1),
        ("the last of eight free", 7, 8, true, 8),
        ("all eight taken", 8, 8, false, 8),
        ("none of eight taken", 0, 8, true, 1),
    ];
    for (row, before, capacity, answer, after) in rows {
        let taken = AtomicUsize::new(before);
        assert_eq!(try_take_place(&taken, capacity), answer, "{row}");
        assert_eq!(taken.load(Ordering::SeqCst), after, "{row}");
    }
}
