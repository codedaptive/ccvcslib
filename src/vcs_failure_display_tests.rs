// codechi:test zut
use crate::VcsFailure;

#[test]
fn unit_v1_displays_the_message_and_the_signal_when_set() {
    let args = || vec!["cat-file".to_string(), "--batch".to_string()];
    let rows = [
        ("no signal", VcsFailure::new("fatal: bad object", Some(128)), "fatal: bad object"),
        (
            "signal with message",
            VcsFailure { args: args(), signal: Some(9), ..VcsFailure::new("fatal: x", None) },
            "fatal: x; git cat-file --batch was stopped by signal 9",
        ),
        (
            "signal with empty message",
            VcsFailure { args: args(), signal: Some(9), ..VcsFailure::new("", None) },
            "git cat-file --batch was stopped by signal 9",
        ),
    ];
    for (label, failure, expected) in rows {
        assert_eq!(failure.to_string(), expected, "{label}");
    }
}
