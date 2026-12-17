// codechi:test zut
use super::in_process_place::InProcessPlace;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn dropping_a_place_gives_it_back() {
    // (row, places taken while it is held, places taken after it is dropped)
    let rows = [("the only place", 1, 0), ("one of three", 3, 2), ("the eighth of eight", 8, 7)];
    for (row, held, after) in rows {
        let taken: &'static AtomicUsize = Box::leak(Box::new(AtomicUsize::new(held)));
        drop(InProcessPlace { taken });
        assert_eq!(taken.load(Ordering::SeqCst), after, "{row}");
    }
}
