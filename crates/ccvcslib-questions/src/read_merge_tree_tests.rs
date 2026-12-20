// codechi:test zut
//! Unit tests of `read_merge_tree` over merge-tree exits and outputs written as literals.

use super::read_merge_tree::read_merge_tree;
use ccvcslib_data::{MergeOutcome, Revision, VcsError, VcsFailure};

#[test]
fn read_merge_tree_reads_each_exit() {
    let tree = "a".repeat(40);
    let clean = format!("{tree}\0");
    let conflicted = format!("{tree}\0conflict\0dir/b c\0\x001\0conflict\0Auto-merging\0Auto-merging conflict\0");
    let cut_off = format!("{tree}\0a\0b");
    let failed = |message: &str, exit_status| Err(VcsError::Failed(VcsFailure::new(message, exit_status)));
    for (status, stdout, stderr, expected) in [
        (Some(0), clean.as_str(), "", Ok(MergeOutcome::Clean { tree: Revision(tree.clone()) })),
        (
            Some(1),
            conflicted.as_str(),
            "",
            Ok(MergeOutcome::Conflicted {
                tree: Revision(tree.clone()),
                paths: vec!["conflict".into(), "dir/b c".into()],
            }),
        ),
        (Some(1), cut_off.as_str(), "", failed("merge-tree answer ends in a path with no NUL: \"b\"", None)),
        (Some(1), "", "fatal: refusing to merge unrelated histories\n", failed("fatal: refusing to merge unrelated histories", Some(1))),
        (Some(0), "", "", failed("merge-tree answered no tree id: \"\"", None)),
        (Some(128), "", "fatal: bad revision\n", failed("fatal: bad revision", Some(128))),
    ] {
        assert_eq!(read_merge_tree(status, stdout.as_bytes(), stderr.as_bytes()), expected, "{status:?} {stdout:?}");
    }
}
