use crate::VcsFailure;

#[test]
fn unit_v1_new_gives_message_and_status_without_args_or_signal() {
    for (status, label) in [(Some(128), "with Some(128)"), (None, "with None")] {
        let failure = VcsFailure::new("fatal: bad object", status);
        assert_eq!(failure.message, "fatal: bad object", "{label}");
        assert_eq!(failure.exit_status, status, "{label}");
        assert_eq!(failure.args, Vec::<String>::new(), "{label}");
        assert_eq!(failure.signal, None, "{label}");
    }
}
