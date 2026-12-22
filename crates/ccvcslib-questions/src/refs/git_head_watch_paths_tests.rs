// codechi:test zut
use crate::git_head_watch_paths;
use ccvcslib_data::VcsError::Failed;
use ccvcslib_run_api::{GitFilesAsked::*, ScriptedGitFiles, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[test]
fn watches_head() {
    let text = |value: &str| File(value.as_bytes().to_vec());
    let folder = || Folder(vec![]);
    let linked = || text("gitdir: admin");
    let tables = || text("[extensions]\nrefStorage = reftable");
    let dot = "w/.git";
    let cfg = "w/.git/config";
    let head = "w/.git/HEAD";
    let loose = "w/.git/refs/heads/f";
    let packed = "w/.git/packed-refs";
    let list = "w/.git/reftable/tables.list";
    let own_list = "w/admin/reftable/tables.list";
    let common_list = "w/main/reftable/tables.list";
    let own = "w/admin/HEAD";
    let common = "w/admin/commondir";
    let kind = |p: &str| Kind(p.into(), false);
    let read = |p: &str| ReadBytes(p.into());
    let start = [kind(dot), Kind(dot.into(), true), read(cfg), read(head)];
    let pointer = [kind(dot), Kind(dot.into(), true), read(dot), read(common), read("w/main/config")];
    for (label, tree, prefix, extra, expected) in [
        ("absent", vec![], &start[..1], vec![], Err("no .git of its own")),
        ("unknown", vec![(dot, Link("gone".into()))], &start[..2], vec![], Err(dot)),
        ("config", vec![(dot, folder()), (cfg, Refused(ErrorKind::PermissionDenied))], &start[..3], vec![], Err(cfg)),
        ("encoding", vec![(dot, folder()), (cfg, File(vec![255]))], &start[..3], vec![], Err(cfg)),
        ("storage", vec![(dot, folder()), (cfg, text("[extensions]\nrefStorage = other"))],
            &start[..3], vec![], Err("other")),
        ("missing", vec![(dot, folder())], &start[..], vec![], Err(head)),
        ("garbage", vec![(dot, folder()), (head, text("garbage"))], &start[..], vec![], Err(head)),
        ("escape", vec![(dot, folder()), (head, text("ref: refs/../outside"))], &start[..], vec![], Err(head)),
        ("detached", vec![(dot, folder()), (head, text("0123456789012345678901234567890123456789")),
            (packed, text(""))], &start[..], vec![], Ok(vec![head])),
        ("dangling", vec![(dot, folder()), (head, text("ref:refs/heads/f")), (loose, Link("gone".into()))],
            &start[..], vec![kind(loose), kind(packed)], Ok(vec![head, loose])),
        ("symbolic", vec![(dot, folder()), (cfg, text("[extensions]\nrefStorage = files")),
            (head, text("ref: \trefs/heads/f\n")), (loose, text("ref: refs/heads/x")), (packed, text(""))],
            &start[..], vec![kind(loose), kind(packed)], Ok(vec![head, loose, packed])),
        ("nested", vec![(dot, folder()), (head, text("ref: refs/heads/f/x")), ("w/.git/refs/heads", folder()),
            (packed, text(""))], &start[..], vec![kind("w/.git/refs/heads/f/x"), kind(loose),
                kind("w/.git/refs/heads"), kind(packed)], Ok(vec![head, "w/.git/refs/heads", packed])),
        ("unborn", vec![(dot, folder()), (head, text("ref: refs/heads/f")), ("w/.git/refs/heads", folder())],
            &start[..], vec![kind(loose), kind("w/.git/refs/heads"), kind(packed)], Ok(vec![head, "w/.git/refs/heads"])),
        ("separate", vec![(dot, linked()), (own, text("ref: refs/heads/f")), ("w/admin/refs/heads/f", text(""))],
            &pointer[..4], vec![read("w/admin/config"), read(own), kind("w/admin/refs/heads/f"), kind("w/admin/packed-refs")],
            Ok(vec![own, "w/admin/refs/heads/f"])),
        ("no list", vec![(dot, folder()), (cfg, tables())], &start[..3], vec![kind(list)], Err(list)),
        ("one stack", vec![(dot, folder()), (cfg, tables()), (list, text(""))], &start[..3],
            vec![kind(list), kind(list)], Ok(vec![list])),
        ("linked stacks", vec![(dot, linked()), (common, text("../main")), ("w/main/config", tables()),
            (own_list, text("")), (common_list, text(""))], &pointer[..], vec![kind(own_list), kind(common_list)],
            Ok(vec![own_list, common_list])),
        ("missing common stack", vec![(dot, linked()), (common, text("../main")), ("w/main/config", tables()),
            (own_list, text(""))], &pointer[..], vec![kind(own_list), kind(common_list)], Err(common_list)),
    ] {
        let files = ScriptedGitFiles::new(tree.into_iter().map(|(p, e)| (p.into(), e)).collect(), None);
        let answer = git_head_watch_paths(&files, Path::new("w"));
        match expected {
            Ok(paths) => assert_eq!(answer, Ok(paths.into_iter().map(PathBuf::from).collect()), "{label}"),
            Err(name) => assert!(matches!(&answer, Err(Failed(e)) if e.message.replace('\\', "/").contains(name)),
                "{label}: {answer:?}"),
        }
        assert_eq!(files.asked(), [prefix, &extra].concat(), "{label}");
    }
    for (target, watched) in [
        ("refs/heads/f", "w/main/refs/heads/f"),
        ("refs/worktree/f", "w/admin/refs/worktree/f"),
        ("refs/bisect/f", "w/admin/refs/bisect/f"),
        ("refs/rewritten/f", "w/admin/refs/rewritten/f"),
    ] {
        let files = ScriptedGitFiles::new(vec![
            (dot.into(), linked()), (common.into(), text("../main")), (own.into(), text(&format!("ref: {target}"))),
            (watched.into(), text("")), ("w/main/packed-refs".into(), text("")),
        ], None);
        assert_eq!(git_head_watch_paths(&files, Path::new("w")),
            Ok(vec![own.into(), watched.into(), "w/main/packed-refs".into()]), "{target}");
        assert_eq!(files.asked(), [pointer.as_slice(), &[read(own), kind(watched), kind("w/main/packed-refs")]].concat());
    }
}
