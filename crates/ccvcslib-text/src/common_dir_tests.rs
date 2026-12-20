// codechi:test zut
use crate::common_dir::common_dir;
use std::path::{Path, PathBuf};

#[test]
fn common_dir_joins_the_first_line_to_the_git_dir_and_resolves_it_by_name() {
    let git_dir = Path::new("/r/.git/worktrees/wt");
    let rows: [(&str, &[u8], Option<&str>); 6] = [
        ("relative, as git writes it", b"../..\n", Some("/r/.git")),
        ("absolute replaces the git dir", b"/s/.git\n", Some("/s/.git")),
        ("trailing whitespace dropped", b"../.. \r\n", Some("/r/.git")),
        ("dot parts removed", b"./../../.\n", Some("/r/.git")),
        ("empty", b"", None),
        ("empty first line", b"\n../..\n", None),
    ];
    for (case, bytes, expected) in rows {
        assert_eq!(common_dir(git_dir, bytes), expected.map(PathBuf::from), "{case}");
    }
}
