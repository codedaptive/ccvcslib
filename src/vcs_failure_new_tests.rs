// codechi:test zut
use crate::VcsFailure;

#[test]
fn unit_v1_new_gives_message_and_status_without_args_signal_or_os_error() {
    for (status, message, expected, label) in [
        (Some(128), "fatal: bad object", "fatal: bad object", "with Some(128)"),
        (None, "fatal: bad object", "fatal: bad object", "with None"),
        (
            Some(128),
            "fatal: unable to access 'https://user:pa/ss@127.0.0.1:1/x.git/': URL rejected",
            "fatal: unable to access 'https://***@127.0.0.1:1/x.git/': URL rejected",
            "credentials in message",
        ),
    ] {
        let failure = VcsFailure::new(message, status);
        assert_eq!(failure.message, expected, "{label}");
        assert_eq!(failure.exit_status, status, "{label}");
        assert_eq!(failure.args, Vec::<String>::new(), "{label}");
        assert_eq!(failure.signal, None, "{label}");
        assert_eq!(failure.os_error, None, "{label}");
    }
}
