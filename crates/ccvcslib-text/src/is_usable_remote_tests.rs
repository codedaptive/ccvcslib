// codechi:test zut
use crate::is_usable_remote::is_usable_remote;

#[test]
fn is_usable_remote_refuses_empty_dash_led_and_nul_names() {
    let rows = [
        ("origin", true),
        ("up-stream", true),
        ("", false),
        ("-oops", false),
        ("--upload-pack=x", false),
        ("orig\0in", false),
    ];
    for (remote, expected) in rows {
        assert_eq!(is_usable_remote(remote), expected, "{remote:?}");
    }
}
