// codechi:test zut
use crate::exit_signal::exit_signal;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

#[test]
fn exit_signal_names_the_signal_only_when_one_ended_the_process() {
    let rows = [("killed by 9", 9, Some(9)), ("exit 128", 128 << 8, None), ("exit 0", 0, None)];
    for (name, raw, expected) in rows {
        assert_eq!(exit_signal(&ExitStatus::from_raw(raw)), expected, "{name}");
    }
}
