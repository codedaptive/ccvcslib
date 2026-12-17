// codechi:test zut
use crate::gitdir_first_line::gitdir_first_line;

#[test]
fn gitdir_first_line_reads_the_target_after_the_exact_prefix_on_the_first_line() {
    let rows: [(&str, &[u8], Option<&str>); 9] = [
        ("absolute target", b"gitdir: /r/.git/worktrees/wt\n", Some("/r/.git/worktrees/wt")),
        ("relative target, trailing whitespace dropped", b"gitdir: ../r/.git/worktrees/wt \r\n", Some("../r/.git/worktrees/wt")),
        ("no line feed", b"gitdir: x", Some("x")),
        ("space after the prefix kept", b"gitdir:  x", Some(" x")),
        ("no space after the colon", b"gitdir:x\n", None),
        ("empty target", b"gitdir: \n", None),
        ("prefix only on a later line", b"other\ngitdir: x\n", None),
        ("other text", b"not a pointer\n", None),
        ("not UTF-8", b"gitdir: \xff\n", None),
    ];
    for (case, bytes, expected) in rows {
        assert_eq!(gitdir_first_line(bytes), expected, "{case}");
    }
}
