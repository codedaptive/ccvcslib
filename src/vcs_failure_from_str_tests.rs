// codechi:test zut
use crate::VcsFailure;

#[test]
fn unit_v1_from_str_keeps_the_message_with_no_exit_status() {
    assert_eq!(
        VcsFailure::from("not a revision id"),
        VcsFailure::new("not a revision id", None)
    );
}
