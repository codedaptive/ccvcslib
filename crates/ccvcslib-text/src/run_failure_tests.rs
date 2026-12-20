// codechi:test zut
use crate::run_failure::run_failure;
use ccvcslib_data::{VcsError, VcsFailure};
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

#[test]
fn run_failure_gives_a_failed_its_masked_args_and_signal_and_keeps_other_errors() {
    let killed = ExitStatus::from_raw(9);
    let args = ["ls-remote", "https://u:p@h/x"];
    let expected = {
        let mut value = VcsFailure::new("", None);
        value.message = "boom".into();
        value.exit_status = None;
        value.args = vec!["ls-remote".into(), "https://***@h/x".into()];
        value.signal = Some(9);
        value.os_error = None;
        value
    };
    let rows = [
        ("failed", VcsError::Failed(VcsFailure::new("boom", None)), VcsError::Failed(expected)),
        ("unavailable", VcsError::Unavailable, VcsError::Unavailable),
        ("not a working copy", VcsError::NotAWorkingCopy, VcsError::NotAWorkingCopy),
    ];
    for (name, error, want) in rows {
        assert_eq!(run_failure(error, &args, &killed), want, "{name}");
    }
}
