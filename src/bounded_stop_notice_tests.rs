// codechi:test zut
use crate::bounded_stop_notice::bounded_stop_notice;
use std::path::Path;
use std::time::Duration;

#[test]
fn bounded_stop_notice_masks_url_passwords_in_its_args() {
    let rows = [
        (
            "cap only",
            Duration::MAX,
            ["fetch", "https://user:pa/ss@host/x"],
            "[ccvcslib] git fetch https://***@host/x in /r was stopped: running for 60 s.",
        ),
        (
            "stall and cap",
            Duration::from_secs(5),
            ["ls-remote", "https://u:secret@h/r.git"],
            "[ccvcslib] git ls-remote https://***@h/r.git in /r was stopped: stuck for 5 s or running for 60 s.",
        ),
    ];
    let failures: Vec<_> = rows.into_iter().filter_map(|(name, stall, args, expected)| {
        let actual = bounded_stop_notice(&args, Path::new("/r"), stall, Duration::from_secs(60));
        (actual != expected).then_some((name, actual, expected))
    }).collect();
    assert!(failures.is_empty(), "notice rows (name, actual, expected): {failures:#?}");
}
