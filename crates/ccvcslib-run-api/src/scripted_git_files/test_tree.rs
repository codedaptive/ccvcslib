use super::Tree;
use crate::ScriptedPath::{self, File, Folder, Link, Other, Refused, Unreachable};
use std::io::ErrorKind::PermissionDenied;
use std::path::PathBuf;

pub(super) fn tree() -> Tree {
    let mut entries: Vec<(String, ScriptedPath)> = [
        ("/root/folder", Folder(vec![])),
        ("/root/folder/a", File(vec![])),
        ("/root/other", Other),
        ("/root/refused", Refused(PermissionDenied)),
        ("/root/denied", Unreachable(PermissionDenied)),
        ("/root/absolute", Link("/root/folder".into())),
        ("/root/nest/inner/relative", Link("../../folder/a".into())),
        ("/root/nest/beside", Link("inner".into())),
        ("/root/to_file", Link("folder/a".into())),
        ("/root/to_slash", Link("folder/a/".into())),
        ("/root/chain", Link("to_file".into())),
        ("/root/to_missing", Link("gone".into())),
        ("../up/folder/a", File(vec![])),
        ("rel/link", Link("../../up/folder".into())),
        ("/hop/41", File(vec![])),
    ]
    .into_iter()
    .map(|(path, entry)| (path.to_owned(), entry))
    .collect();
    let hop = |hop: u32| (format!("/hop/{hop}"), Link((hop + 1).to_string().into()));
    entries.extend((0..41).map(hop));
    entries.into_iter().map(|(path, entry)| (PathBuf::from(path), entry)).collect()
}
