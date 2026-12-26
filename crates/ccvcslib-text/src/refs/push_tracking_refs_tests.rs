// codechi:test zut
use crate::push_tracking_refs;

/// One case: its name, the config bytes, the remote pushed to, the pushed refs, and the tracking refs moved.
type Row<'a> = (&'a str, &'a [u8], &'a str, &'a [&'a str], &'a [&'a str]);

#[test]
fn push_tracking_refs_maps_through_the_fetch_refspecs() {
    let origin = b"remote.origin.url\n/srv/remote.git\0remote.origin.fetch\n+refs/heads/*:refs/remotes/origin/*\0";
    let rows: [Row; 10] = [
        (
            "default refspec, by name",
            origin,
            "origin",
            &["refs/heads/main", "refs/heads/topic"],
            &["refs/remotes/origin/main", "refs/remotes/origin/topic"],
        ),
        ("by exact url", origin, "/srv/remote.git", &["refs/heads/main"], &["refs/remotes/origin/main"]),
        ("url with a trailing slash maps nothing", origin, "/srv/remote.git/", &["refs/heads/main"], &[]),
        ("a ref no refspec matches maps nothing", origin, "origin", &["refs/tags/v1"], &[]),
        (
            "negative refspec still names the negated ref",
            b"remote.origin.url\n/srv/remote.git\0remote.origin.fetch\n+refs/heads/*:refs/remotes/origin/*\0\
              remote.origin.fetch\n^refs/heads/wip\0",
            "origin",
            &["refs/heads/wip", "refs/heads/main"],
            &["refs/remotes/origin/wip", "refs/remotes/origin/main"],
        ),
        (
            "negative refspec with a dst is skipped",
            b"remote.origin.url\n/srv/remote.git\0remote.origin.fetch\n^refs/heads/wip:refs/remotes/origin/elsewhere\0\
              remote.origin.fetch\n+refs/heads/*:refs/remotes/origin/*\0",
            "origin",
            &["refs/heads/wip"],
            &["refs/remotes/origin/wip"],
        ),
        (
            "refspec with no dst is skipped",
            b"remote.origin.url\n/srv/remote.git\0remote.origin.fetch\nrefs/heads/main\0\
              remote.origin.fetch\n+refs/heads/*:refs/remotes/origin/*\0",
            "origin",
            &["refs/heads/main"],
            &["refs/remotes/origin/main"],
        ),
        (
            "non-glob refspec, first match wins",
            b"remote.up.url\n/srv/up.git\0remote.up.fetch\nrefs/heads/main:refs/remotes/up/trunk\0\
              remote.up.fetch\n+refs/heads/*:refs/remotes/up/*\0",
            "up",
            &["refs/heads/main", "refs/heads/main"],
            &["refs/remotes/up/trunk"],
        ),
        ("no fetch config", b"remote.origin.url\n/srv/remote.git\0", "origin", &["refs/heads/main"], &[]),
        (
            "remote name holding a dot",
            b"remote.a.b.url\n/srv/ab.git\0remote.a.b.fetch\n+refs/heads/*:refs/remotes/a.b/*\0",
            "a.b",
            &["refs/heads/x"],
            &["refs/remotes/a.b/x"],
        ),
    ];
    for (name, config, remote, pushed, expected) in rows {
        assert_eq!(push_tracking_refs(config, remote, pushed), expected, "{name}");
    }
}
