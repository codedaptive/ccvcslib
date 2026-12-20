// codechi:test zut
use std::path::PathBuf;

use crate::parse_worktree_list::parse_worktree_list;
use ccvcslib_data::{Revision, SiblingWorkingCopy};

fn copy(root: &str, revision: Option<&str>, branch: Option<&str>) -> SiblingWorkingCopy {
    SiblingWorkingCopy {
        root: PathBuf::from(root),
        revision: revision.map(|id| Revision(id.into())),
        branch: branch.map(String::from),
    }
}

#[test]
fn unit_a_parses_heads_and_branches_and_preserves_printed_paths() {
    let input = "worktree relative/main\nHEAD  abc123  \nbranch refs/heads/main\n\nworktree /other tree\nHEAD def456\ndetached\n";
    assert_eq!(parse_worktree_list(input), vec![
        copy("relative/main", Some("abc123"), Some("refs/heads/main")),
        copy("/other tree", Some("def456"), None),
    ]);
}

#[test]
fn unit_a_bare_and_missing_or_empty_heads_have_no_revision() {
    let input = "worktree /bare\nHEAD abc\nbranch refs/heads/x\nbare\n\nworktree /missing\nbranch refs/heads/new\n\nworktree /empty\nHEAD  \n";
    assert_eq!(parse_worktree_list(input), vec![
        copy("/bare", None, None),
        copy("/missing", None, Some("refs/heads/new")),
        copy("/empty", None, None),
    ]);
}

#[test]
fn unit_a_accepts_crlf_and_ignores_lines_outside_a_block() {
    let input = "HEAD ignored\r\nbranch refs/heads/ignored\r\nworktree /one\r\nHEAD abc\r\nbranch refs/heads/one\r\n\r\nHEAD ignored\r\nworktree /two\r\nbare\r\n";
    assert_eq!(parse_worktree_list(input), vec![
        copy("/one", Some("abc"), Some("refs/heads/one")),
        copy("/two", None, None),
    ]);
}
