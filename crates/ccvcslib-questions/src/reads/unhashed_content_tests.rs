// codechi:test zut
use super::unhashed_content::unhashed_content;
use ccvcslib_data::PathContent::{Folder, Missing};
use ccvcslib_run_api::{GitFilesAsked, ScriptedGitFiles, ScriptedPath};
use std::path::Path;

#[test]
fn classifies_without_following_links() {
    for (name, expected) in [
        ("missing", Some(Missing)), ("dir", Some(Folder)), ("file", None), ("link", None), ("broken", None),
    ] {
        let files = ScriptedGitFiles::new(vec![
            ("dir".into(), ScriptedPath::Folder(vec![])),
            ("file".into(), ScriptedPath::File(vec![])),
            ("link".into(), ScriptedPath::Link("dir".into())),
            ("broken".into(), ScriptedPath::Link("missing".into())),
        ], None);
        assert_eq!(unhashed_content(&files, Path::new(name)), expected, "{name}");
        assert_eq!(files.asked(), [GitFilesAsked::Kind(name.into(), false)], "{name}");
    }
}
