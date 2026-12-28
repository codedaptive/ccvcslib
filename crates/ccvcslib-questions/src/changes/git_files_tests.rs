// codechi:test zut
use super::git_files;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, WorkingCopyFiles};
use ccvcslib_run_api::{GitFilesAsked::Exists, GitLimit, GitReply, ScriptedGitFiles, ScriptedPath};
use std::path::Path;
#[cfg(unix)]
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

#[test]
fn files_requests_and_answers() {
    let dir = Path::new("repo");
    let staged = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t", "--recurse-submodules"][..];
    let plain = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t"][..];
    let other = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-o", "--exclude-standard"][..];
    let ok = |bytes: &[u8]| GitReply::Ok(bytes.to_vec());
    let listings = |index: &[u8], untracked| vec![ok(index), ok(index), untracked];
    let empty = WorkingCopyFiles::default();
    for (replies, args, probes, expected) in [
        (listings(b"H 160000 abcd 0\tmodule\0", ok(b"")), vec![staged, plain, other], vec![],
            Ok(WorkingCopyFiles { nested: vec!["module".into()], ..empty.clone() })),
        (listings(b"S 160000 abcd 0\tvendor/lib\0", ok(b"")), vec![staged, plain, other], vec![],
            Ok(WorkingCopyFiles { nested: vec!["vendor/lib".into()], ..empty.clone() })),
        (listings(b"H 100644 abcd 0\tfile\0", ok(b"")), vec![staged, plain, other], vec![],
            Ok(WorkingCopyFiles { tracked: vec!["file".into()], ..empty.clone() })),
        (listings(b"S 100644 abcd 0\tmissing\0", ok(b"")), vec![staged, plain, other],
            vec![Exists(dir.join("missing"))], Ok(empty.clone())),
        (listings(b"S 100644 abcd 0\tkept\0", ok(b"")), vec![staged, plain, other], vec![Exists(dir.join("kept"))],
            Ok(WorkingCopyFiles { tracked: vec!["kept".into()], ..empty.clone() })),
        #[cfg(unix)]
        (listings(b"H 100644 abcd 0\tcaf\xe9\0", ok(b"")), vec![staged, plain, other], vec![],
            Ok(WorkingCopyFiles { tracked: vec![OsStr::from_bytes(b"caf\xe9").into()], ..empty.clone() })),
        #[cfg(unix)]
        (listings(b"S 100644 abcd 0\tcaf\xe9\0", ok(b"")), vec![staged, plain, other],
            vec![Exists(dir.join(OsStr::from_bytes(b"caf\xe9")))],
            Ok(WorkingCopyFiles { tracked: vec![OsStr::from_bytes(b"caf\xe9").into()], ..empty.clone() })),
        #[cfg(unix)]
        (listings(b"S 100644 abcd 0\tcaf\xff\0", ok(b"")), vec![staged, plain, other],
            vec![Exists(dir.join(OsStr::from_bytes(b"caf\xff")))], Ok(empty.clone())),
        #[cfg(unix)]
        (listings(b"", ok(b"caf\xff\0")), vec![staged, plain, other], vec![],
            Ok(WorkingCopyFiles { untracked: vec![OsStr::from_bytes(b"caf\xff").into()], ..empty.clone() })),
        (listings(b"", ok(b"z\0\0a/\0")), vec![staged, plain, other], vec![],
            Ok(WorkingCopyFiles { untracked: vec!["z".into(), "a/".into()], ..empty })),
        (vec![outside(), ok(b"H 100644 abcd 0\tfile\0")], vec![staged], vec![], Err(VcsError::NotAWorkingCopy)),
        (listings(b"H 100644 abcd 0\tfile\0", outside()), vec![staged, plain, other], vec![], Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(replies);
        let files = ScriptedGitFiles::new(vec![
            (dir.join("kept"), ScriptedPath::File(vec![])),
            #[cfg(unix)]
            (dir.join(OsStr::from_bytes(b"caf\xe9")), ScriptedPath::File(vec![])),
        ], None);
        let actual = git_files(&run, &files, Hook, dir);
        assert_eq!(actual, expected);
        if let (Ok(listing), Ok(want)) = (actual, expected) {
            for (path, name) in listing.untracked.iter().zip(&want.untracked) {
                assert_eq!(path.as_os_str(), name.as_os_str());
            }
        }
        check(&run, &args, GitLimit::Bounded);
        assert_eq!(files.asked(), probes);
    }
}
