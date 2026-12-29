// codechi:test zut
use crate::git_is_sparse;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitAsked, GitFilesAsked::*, GitLimit, GitReply, GitScripted};
use ccvcslib_run_api::{ScriptedGitFiles, ScriptedGitRun, ScriptedPath::*};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn reads_index_or_tags() {
    let empty = [b"DIRC\0\0\0\x02".as_slice(), &[0; 24]].concat();
    let marked = [b"DIRC\0\0\0\x03\0\0\0\x01".as_slice(), &[0; 60], b"@\x01@\0x\0", &[0; 26]].concat();
    let sha256 = [b"DIRC\0\0\0\x04\0\0\0\x01".as_slice(), &[0; 72], b"@\x01@\0\0x\0", &[0; 32]].concat();
    let split = [b"DIRC\0\0\0\x02\0\0\0\0link".as_slice(), &[0; 24]].concat();
    let plain = || File(vec![]);
    let skip = || Some(GitReply::Ok(b"H f\0S a\0".to_vec()));
    let refused = || Refused(ErrorKind::PermissionDenied);
    let calls = [Kind("w/.git".into(), true), ReadBytes("w/.git/index".into()),
        ReadBytes("w/.git/commondir".into()), ReadBytes("w/.git/config".into())];
    for (label, count, index, common, config, reply, expected) in [
        ("no entry", 1, None, None, plain(), skip(), Ok(true)),
        ("no tag", 1, None, None, plain(), Some(GitReply::Ok(b"H S file\0Sx\0".to_vec())), Ok(false)),
        ("failed", 1, None, None, plain(), Some(GitReply::Unavailable), Err(VcsError::Unavailable)),
        ("no index", 2, None, None, plain(), None, Ok(false)),
        ("unreadable", 2, Some(refused()), None, plain(), skip(), Ok(true)),
        ("no common", 3, Some(plain()), Some(refused()), plain(), skip(), Ok(true)),
        ("empty common", 3, Some(plain()), Some(plain()), plain(), skip(), Ok(true)),
        ("config", 4, Some(plain()), None, refused(), skip(), Ok(true)),
        ("hash", 4, Some(File(empty.clone())), None, File(b"[extensions]\nobjectFormat=other".to_vec()), skip(), Ok(true)),
        ("short", 4, Some(plain()), None, plain(), skip(), Ok(true)),
        ("version", 4, Some(File(b"DIRC\0\0\0\x05".to_vec())), None, plain(), skip(), Ok(true)),
        ("split", 4, Some(File(split)), None, plain(), skip(), Ok(true)),
        ("v2", 4, Some(File(empty)), None, plain(), None, Ok(false)),
        ("v3", 4, Some(File(marked)), None, plain(), None, Ok(true)),
    ] {
        let mut tree = vec![];
        if count > 1 { tree.extend([("w/.git".into(), Folder(vec![])), ("w/.git/config".into(), config)]); }
        if let Some(index) = index { tree.push(("w/.git/index".into(), index)); }
        if let Some(common) = common { tree.push(("w/.git/commondir".into(), common)); }
        let files = ScriptedGitFiles::new(tree, None);
        let fallback = reply.is_some();
        let run = ScriptedGitRun::new(reply.into_iter().map(|r| GitScripted::Reply(Ok(r))).collect());
        assert_eq!(git_is_sparse(&run, &files, GitEnvPolicy::Lifecycle, Path::new("w")), expected, "{label}");
        assert_eq!(files.asked(), calls[..count], "{label}");
        let asked = run.asked();
        if !fallback {
            assert!(asked.is_empty(), "{label}");
            continue;
        }
        let [GitAsked::Reply(req)] = asked.as_slice() else { panic!("{label}: {asked:?}") };
        assert_eq!(req.cwd, Path::new("w"));
        assert_eq!(req.args, ["-c", "diff.autoRefreshIndex=false", "ls-files", "-t", "-z", "--", ":/"]);
        assert_eq!(req.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())), ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())), ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
        assert_eq!(req.policy, GitEnvPolicy::Lifecycle);
        assert_eq!(req.limit, GitLimit::Bounded);
        assert!(req.stdin.is_none() && req.control.is_none());
    }
    let files = ScriptedGitFiles::new(vec![
        ("w/.git".into(), File(b"gitdir: admin".to_vec())), ("w/admin/index".into(), File(sha256)),
        ("w/admin/commondir".into(), File(b"../main".to_vec())),
        ("w/main/config".into(), File(b"[extensions]\nobjectFormat = sha256\n".to_vec())),
    ], None);
    let run = ScriptedGitRun::new(vec![]);
    assert_eq!(git_is_sparse(&run, &files, GitEnvPolicy::Lifecycle, Path::new("w")), Ok(true), "linked v4");
    assert!(run.asked().is_empty());
    assert_eq!(files.asked(), [Kind("w/.git".into(), true), ReadBytes("w/.git".into()),
        ReadBytes("w/admin/index".into()), ReadBytes("w/admin/commondir".into()), ReadBytes("w/main/config".into())]);
}
