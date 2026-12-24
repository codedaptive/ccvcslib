// codechi:test zut
use crate::bounded_stop_notice;
use ccvcslib_data::FiredBound;
use std::path::Path;
use std::time::Duration;

#[test]
fn bounded_stop_notice_names_the_bound_that_fired() {
    let rows: [(&str, FiredBound, &[&str], &str); 3] = [
        (
            "cap only",
            FiredBound::Cap(Duration::from_secs(60)),
            &["fetch", "https://user:pa/ss@host/x"],
            "[ccvcslib] git fetch https://***@host/x in /r was stopped: running for 60 s.",
        ),
        (
            "stall",
            FiredBound::Stall(Duration::from_secs(5)),
            &["ls-remote", "https://u:secret@h/r.git"],
            "[ccvcslib] git ls-remote https://***@h/r.git in /r was stopped: stuck for 5 s.",
        ),
        (
            "cap 3 seconds",
            FiredBound::Cap(Duration::from_secs(3)),
            &["status"],
            "[ccvcslib] git status in /r was stopped: running for 3 s.",
        ),
    ];
    let failures: Vec<_> = rows.into_iter().filter_map(|(name, fired, args, expected)| {
        let actual = bounded_stop_notice(args, Path::new("/r"), fired);
        (actual != expected).then_some((name, actual, expected))
    }).collect();
    assert!(failures.is_empty(), "notice rows (name, actual, expected): {failures:#?}");
}
