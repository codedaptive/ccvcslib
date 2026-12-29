// codechi:test zut
use super::account_gitlinks;
use super::staged_listing_tests::outside;
use ccvcslib_data::{GitEnvPolicy::Hook, Stop, VcsError};
use ccvcslib_run_api::{GitAsked, GitLimit, GitReply, GitScripted, ScriptedGitFiles, ScriptedGitRun, ScriptedPath};
use std::path::Path;
#[cfg(unix)]
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

#[test]
fn account_gitlinks_checks_each_recursed_index_against_the_root_listing() {
    let dir = Path::new("repo");
    let g: &Path = &dir.join("g");
    let h: &Path = &dir.join("g/h");
    #[cfg(unix)]
    let cafe: &Path = &dir.join(OsStr::from_bytes(b"caf\xe9"));
    let plain = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t"][..];
    let top = &["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-toplevel"][..];
    let index = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z"][..];
    let ok = |bytes: &[u8]| Ok(GitReply::Ok(bytes.to_vec()));
    let root = (dir, plain, ok(b"H 160000 abcd 0\tg\0"));
    let nested = (g, plain, ok(b"S 160000 abcd 0\th\0"));
    let own_top = (g, top, ok(b"cwd/repo/g\n"));
    let missing = Err(VcsError::Failed("submodule not listed: g".into()));
    let stopped = VcsError::Stopped { stop: Stop::Cancelled, locks_left: vec![] };
    for (name, recursive, calls, expected) in [
        ("own gitlink", vec![("g".into(), true, false)], vec![root.clone()], Ok(())),
        ("nested gitlink", vec![("g/h".into(), true, true)], vec![root.clone(), nested.clone()], Ok(())),
        ("nested prefix", vec![("g/h/f".into(), false, false)],
            vec![root.clone(), nested.clone(), (h, plain, ok(b"H 100644 abcd 0\tf\0"))], Ok(())),
        ("recursed not a working copy", vec![("g/f".into(), false, false)],
            vec![root.clone(), (g, plain, Ok(GitReply::NotAWorkingCopy))], missing.clone()),
        ("recursed plain failed", vec![("g/f".into(), false, false)],
            vec![root.clone(), (g, plain, Ok(GitReply::Failed("bad index".into())))], missing.clone()),
        ("recursed unavailable", vec![("g/f".into(), false, false)],
            vec![root.clone(), (g, plain, Ok(GitReply::Unavailable))], Err(VcsError::Unavailable)),
        ("recursed stopped", vec![("g/f".into(), false, false)],
            vec![root.clone(), (g, plain, Err(stopped.clone()))], Err(stopped.clone())),
        ("nested plain failed", vec![("g/h/f".into(), false, false)],
            vec![root.clone(), nested.clone(), (h, plain, Err(VcsError::Failed("bad index".into())))],
            Err(VcsError::Failed("submodule not listed: g/h".into()))),
        ("missing nested gitlink", vec![("g/f".into(), false, false), ("h".into(), true, false)],
            vec![root.clone(), nested, (h, top, Ok(outside()))],
            Err(VcsError::Failed("submodule not listed: g/h".into()))),
        ("empty index", vec![],
            vec![root.clone(), own_top.clone(), (g, index, ok(b"")), (g, plain, ok(b""))], Ok(())),
        ("linked folder and resolved top", vec![],
            vec![root.clone(), (g, top, ok(b"real/g\n")), (g, index, ok(b"")), (g, plain, ok(b""))], Ok(())),
        ("unresolved top with trailing carriage return", vec![],
            vec![root.clone(), (g, top, ok(b"cwd/repo/g\r\n"))], missing.clone()),
        ("unresolved gitlink folder", vec![],
            vec![(dir, plain, ok(b"H 160000 abcd 0\tg/h\0")), (h, top, ok(b"real/g\n"))],
            Err(VcsError::Failed("submodule not listed: g/h".into()))),
        ("another top", vec![("g".into(), false, false), ("gg/f".into(), false, false)],
            vec![root.clone(), (g, top, ok(b"cwd/repo\n"))], missing.clone()),
        ("UTF-8 gitlink", vec![],
            vec![(dir, plain, ok(b"H 160000 abcd 0\tcaf\xc3\xa9\0")), (dir.join("café").as_path(), top, Ok(outside()))],
            Err(VcsError::Failed("submodule not listed: café".into()))),
        #[cfg(unix)]
        ("different raw gitlink and top bytes", vec![(OsStr::from_bytes(b"caf\xff").into(), true, false)],
            vec![(dir, plain, ok(b"H 160000 abcd 0\tcaf\xe9\0")), (cafe, top, ok(b"cwd/repo/caf\xff\n"))],
            Err(VcsError::Failed("submodule not listed: caf\\xe9".into()))),
        ("nonempty index", vec![],
            vec![root.clone(), own_top.clone(), (g, index, ok(b"f\0"))], missing.clone()),
        ("not a working copy", vec![], vec![root.clone(), (g, top, Ok(outside()))], missing.clone()),
        ("top refused", vec![],
            vec![root.clone(), (g, top, Ok(GitReply::Failed("bad gitfile".into())))], missing.clone()),
        ("index refused", vec![],
            vec![root.clone(), own_top, (g, index, Ok(GitReply::NotAWorkingCopy))], missing),
        ("unavailable", vec![], vec![root.clone(), (g, top, Ok(GitReply::Unavailable))], Err(VcsError::Unavailable)),
        ("stopped", vec![], vec![root, (g, top, Err(stopped.clone()))], Err(stopped)),
        ("plain listing refused", vec![], vec![(dir, plain, Ok(GitReply::Failed("bad index".into())))],
            Err(VcsError::Failed("bad index".into()))),
    ] {
        let run = ScriptedGitRun::new(calls.iter().map(|(_, _, reply)| GitScripted::Reply(reply.clone())).collect());
        let files = ScriptedGitFiles::new(vec![
            (g.into(), ScriptedPath::Link("../real/g".into())),
            ("cwd/repo/g".into(), ScriptedPath::Link("../../real/g".into())),
            ("real/g".into(), ScriptedPath::Folder(vec![])),
            ("cwd/repo".into(), ScriptedPath::Folder(vec![])),
            #[cfg(unix)]
            (cafe.into(), ScriptedPath::Link(OsStr::from_bytes(b"../cwd/repo/caf\xe9").into())),
            #[cfg(unix)]
            (OsStr::from_bytes(b"cwd/repo/caf\xe9").into(), ScriptedPath::Folder(vec![])),
            #[cfg(unix)]
            (OsStr::from_bytes(b"cwd/repo/caf\xff").into(), ScriptedPath::Folder(vec![])),
        ], None);
        assert_eq!(account_gitlinks(&run, &files, Hook, dir, b"", &recursive), expected, "{name}");
        let asked = run.asked();
        assert_eq!(asked.len(), calls.len(), "{name}");
        for (call, (cwd, args, _)) in asked.iter().zip(calls) {
            let GitAsked::Reply(req) = call else { panic!("{name}: expected reply") };
            assert_eq!(req.cwd.as_os_str(), cwd.as_os_str(), "{name}");
            assert_eq!(req.args, args, "{name}");
            assert_eq!(req.policy, Hook, "{name}");
            assert_eq!(req.limit, GitLimit::Bounded, "{name}");
        }
    }
}
