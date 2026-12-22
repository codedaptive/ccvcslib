// codechi:test zut
use super::holds_git;
use ccvcslib_run_api::{GitFilesAsked::Kind, ScriptedGitFiles, ScriptedPath::*};
use std::path::Path;

#[test]
fn nested_repository() {
    for (tree, expected) in [
        (vec![("sub/.git".into(), Folder(vec![]))], true),
        (vec![("sub/.git".into(), File(b"gitdir: admin".to_vec()))], true),
        (vec![("sub/.git".into(), Link("missing".into()))], true),
        (vec![], false),
    ] {
        let files = ScriptedGitFiles::new(tree, None);
        assert_eq!(holds_git(&files, Path::new("sub")), expected);
        assert_eq!(files.asked(), [Kind("sub/.git".into(), false)]);
    }
}
