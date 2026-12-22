// codechi:test zut
use crate::head_target::HeadTarget;
use crate::read_head_target::read_head_target;

#[test]
fn read_head_target_reads_the_first_line() {
    let sha1 = b"0123456789abcdef0123456789abcdef01234567\n";
    let sha256 = b"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n";
    let rows: [(&str, &[u8], Option<HeadTarget>); 23] = [
        ("ref", b"ref: refs/heads/main\n", Some(HeadTarget::Ref("refs/heads/main"))),
        ("ref without space", b"ref:refs/heads/x", Some(HeadTarget::Ref("refs/heads/x"))),
        ("ref with tab", b"ref:\trefs/heads/x", Some(HeadTarget::Ref("refs/heads/x"))),
        ("ref with several spaces", b"ref:   refs/heads/x", Some(HeadTarget::Ref("refs/heads/x"))),
        ("ref without line feed", b"ref: refs/heads/main", Some(HeadTarget::Ref("refs/heads/main"))),
        ("ref with trailing CR", b"ref: refs/heads/main\r\n", Some(HeadTarget::Ref("refs/heads/main"))),
        ("ref with trailing space", b"ref: refs/heads/a/b  \n", Some(HeadTarget::Ref("refs/heads/a/b"))),
        ("sha1 id", sha1, Some(HeadTarget::Detached)),
        ("sha256 id", sha256, Some(HeadTarget::Detached)),
        ("short id", b"0123456\n", None),
        ("ref: without refs/", b"ref: heads/main\n", None),
        ("ref with parent component", b"ref: refs/../x", None),
        ("ref with dot component", b"ref: refs/./x", None),
        ("ref with empty component", b"ref: refs//x", None),
        ("refs with trailing slash", b"ref: refs/", None),
        ("ref with trailing slash", b"ref: refs/heads/", None),
        ("ref ending in parent component", b"ref: refs/heads/..", None),
        ("ref with vertical tab", b"ref:\x0brefs/heads/x", None),
        ("ref prefix alone", b"ref:", None),
        ("empty", b"", None),
        ("garbage", b"garbage\n", None),
        ("second line ignored", b"garbage\nref: refs/heads/main\n", None),
        ("not UTF-8", b"ref: refs/heads/\xff\n", None),
    ];
    for (case, head, expected) in rows {
        assert_eq!(read_head_target(head), expected, "{case}");
    }
}
