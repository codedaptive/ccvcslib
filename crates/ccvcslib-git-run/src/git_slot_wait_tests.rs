// codechi:test zut
use crate::call_scope::CallScope;
use crate::git_slot_wait::git_slot_wait;
use ccvcslib_data::SlotTry;
use ccvcslib_data::{CallControl, CancelHandle};
use std::time::Duration;

/// Each row: the control armed (None: no scope), whether every try answers `Busy` (else the first answers `Took`),
/// and the answer and the number of tries the wait makes. A stopped call ends the wait after its first `Busy`, as
/// when every slot stays held past the deadline.
#[test]
fn the_wait_ends_on_a_stopped_call_or_a_take() {
    let cancelled = CancelHandle::new();
    cancelled.cancel();
    let rows = [
        ("zero deadline, all held", Some(CallControl::default().deadline(Duration::ZERO)), true, "Busy", 1),
        ("cancelled handle, all held", Some(CallControl::default().cancel(&cancelled)), true, "Busy", 1),
        ("no scope, free at once", None, false, "Took", 1),
    ];
    for (name, control, always_busy, answer, tries) in rows {
        let _scope = control.as_ref().map(CallScope::enter);
        let mut made = 0;
        let got = git_slot_wait(|| {
            made += 1;
            if always_busy {
                SlotTry::Busy
            } else {
                SlotTry::Took(())
            }
        });
        let got = match got {
            SlotTry::Took(()) => "Took",
            SlotTry::Busy => "Busy",
            SlotTry::Unusable => "Unusable",
        };
        assert_eq!((got, made), (answer, tries), "{name}");
    }
}
