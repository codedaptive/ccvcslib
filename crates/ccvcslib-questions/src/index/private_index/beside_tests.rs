// codechi:test zut
use super::PrivateIndex;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath};
use std::path::Path;

#[test]
fn beside_skips_a_used_suffixed_name() {
    let folder = Path::new("copy/.git");
    let first = folder.join("ccvcslib-fill-0.index");
    let second = folder.join("ccvcslib-fill-1.index");
    let files = ScriptedGitFiles::new(vec![(first.clone(), ScriptedPath::Link("absent".into()))], None);
    let private = PrivateIndex::beside(&files, &folder.join("index"));
    assert_eq!(private.path, second);
    assert_eq!(files.asked(), [
        FreshName(folder.into(), "ccvcslib-fill".into()), Kind(first, false),
        FreshName(folder.into(), "ccvcslib-fill".into()), Kind(second, false),
    ]);
}
