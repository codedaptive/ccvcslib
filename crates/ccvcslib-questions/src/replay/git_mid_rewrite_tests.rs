// codechi:test zut
use crate::git_mid_rewrite;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn checks_own_locks() {
    let folder = || Some(Folder(vec![]));
    let pointer = |text: &[u8]| Some(File(text.to_vec()));
    let local = ["w/.git/index.lock", "w/.git/HEAD.lock"];
    let absolute = ["/admin/index.lock", "/admin/HEAD.lock"];
    let relative = ["w/../admin/index.lock"];
    for (label, entry, read, lock, probes, expected) in [
        ("missing", None, false, None, &[][..], false),
        ("clear", folder(), false, None, &local[..], false),
        ("index", folder(), false, Some(local[0]), &local[..1], true),
        ("head", folder(), false, Some(local[1]), &local[..], true),
        ("absolute clear", pointer(b"gitdir: /admin"), true, None, &absolute[..], false),
        ("absolute", pointer(b"gitdir: /admin"), true, Some(absolute[0]), &absolute[..1], true),
        ("relative", pointer(b"gitdir: ../admin"), true, Some("admin/index.lock"), &relative[..], true),
        ("blank absolute", pointer(b"gitdir:\n/admin"), true, Some(absolute[0]), &absolute[..1], true),
        ("blank relative", pointer(b"gitdir:\n../admin"), true, Some("admin/index.lock"), &relative[..], true),
        ("lossy", pointer(b"gitdir: \xff"), true, Some("w/�/index.lock"), &["w/�/index.lock"][..], true),
        ("blank", pointer(b"gitdir:   \n"), true, None, &[][..], false),
        ("other", pointer(b"not-gitdir: w"), true, None, &[][..], false),
        ("refused", Some(Refused(ErrorKind::PermissionDenied)), true, None, &[][..], false),
        ("removed", pointer(b"gitdir: gone"), true, None, &["w/gone/index.lock", "w/gone/HEAD.lock"][..], false),
    ] {
        let mut tree = vec![
            ("w".into(), Folder(vec![])), ("w/index.lock".into(), File(vec![])), ("/admin".into(), Folder(vec![])),
            ("admin".into(), Folder(vec![])),
        ];
        if let Some(entry) = entry { tree.push(("w/.git".into(), entry)); }
        if let Some(lock) = lock { tree.push((lock.into(), File(vec![]))); }
        let files = ScriptedGitFiles::new(tree, None);
        assert_eq!(git_mid_rewrite(&files, Path::new("w")), expected, "{label}");
        let mut calls = vec![Kind("w/.git".into(), true)];
        if read { calls.push(ReadBytes("w/.git".into())); }
        calls.extend(probes.iter().map(|path| Exists(path.into())));
        assert_eq!(files.asked(), calls, "{label}");
    }
}
