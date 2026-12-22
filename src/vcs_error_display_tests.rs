// codechi:test zut
use crate::{Stop, VcsError};
use std::path::PathBuf;

#[test]
fn unit_a_failed_displays_its_message() {
    assert_eq!(VcsError::Failed("fatal: bad object".into()).to_string(), "fatal: bad object");
}

#[test]
fn unit_a_fixed_errors_display_on_one_nonempty_line() {
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable] {
        let text = error.to_string();
        assert!(!text.is_empty());
        assert!(!text.contains('\n'));
        assert!(!text.contains('\r'));
    }
}

#[test]
fn unit_a_stopped_displays_its_stop_and_the_locks_left() {
    let rows = [
        (Stop::DeadlinePassed, vec![], "stopped: deadline passed"),
        (Stop::Cancelled, vec![], "stopped: cancelled"),
        (
            Stop::DeadlinePassed,
            vec![PathBuf::from("/repo/.git/index.lock"), PathBuf::from("/repo/.git/HEAD.lock")],
            "stopped: deadline passed; lock files left: /repo/.git/index.lock, /repo/.git/HEAD.lock",
        ),
    ];
    for (stop, locks_left, expected) in rows {
        assert_eq!(VcsError::Stopped { stop, locks_left }.to_string(), expected);
    }
}
