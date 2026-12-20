// codechi:test zut
use crate::parse_promisor_remote::parse_promisor_remote;

#[test]
fn parse_promisor_remote_names_the_promisor_remote() {
    let rows: [(&[u8], Option<&str>); 12] = [
        (b"", None),
        (b"extensions.partialclone\norigin\x00", Some("origin")),
        (b"remote.Origin.promisor\ntrue\x00extensions.partialclone\nUpstream\x00", Some("Upstream")),
        (b"extensions.partialclone\n\x00remote.origin.promisor\ntrue\x00", Some("origin")),
        (b"remote.origin.promisor\nfalse\x00remote.My.Fork.promisor\nYES\x00", Some("My.Fork")),
        (b"remote.a.promisor\non\x00", Some("a")),
        (b"remote.a.promisor\n1\x00", Some("a")),
        (b"remote.a.promisor\nTrue\x00", Some("a")),
        (b"remote.bare.promisor\x00", Some("bare")),
        (b"remote.x.promisor.promisor\ntrue\x00", Some("x.promisor")),
        (b"remote.a.promisor\n0\x00remote.b.promisor\noff\x00remote.c.promisor\n\x00", None),
        (b"remote.a.promisor\nno\x00", None),
    ];
    for (stdout, expected) in rows {
        assert_eq!(
            parse_promisor_remote(stdout),
            expected.map(String::from),
            "{:?}",
            String::from_utf8_lossy(stdout)
        );
    }
}
