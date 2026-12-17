// codechi:test zut
use super::read_remote_messages::read_remote_messages;

#[test]
fn read_remote_messages_keeps_and_cleans_remote_lines() {
    let cases: &[(&str, &[u8], &[&str])] = &[
        (
            "captured pre-receive stderr",
            b"remote: first line        \nremote: \nremote: with cr        \rremote: after cr        \nremote:   indented           \nremote: on stderr        \nremote: no newline at end\nerror: failed to push some refs to '/Users/bob/devlop/team-ccvcslib/workcrews/lib/scratchpad/push-messages-58nr14pl/pre/remote.git'\n",
            &["first line", "", "with cr", "after cr", "  indented", "on stderr", "no newline at end"],
        ),
        ("terminal escape and padding", b"remote: clear\x1b[K\nremote: spaces   \n", &["clear", "spaces"]),
        ("git error", b"error: failed to push some refs to 'remote'\n", &[]),
        ("crlf", b"remote: windows\r\nremote: next\r\n", &["windows", "next"]),
        ("lossy utf8", b"remote: bad \xff byte\n", &["bad \u{fffd} byte"]),
        ("credentials", b"remote: https://u:p@h/r\n", &["https://***@h/r"]),
        ("empty stderr", b"", &[]),
    ];
    for (name, input, expected) in cases {
        assert_eq!(read_remote_messages(input), *expected, "{name}");
    }
}
