// codechi:test zut
use super::git_files;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, WorkingCopyFiles};
use ccvcslib_run_api::{GitFilesAsked::Exists, GitLimit, GitReply, ScriptedGitFiles, ScriptedPath};
use std::path::Path;

#[test]
fn files_requests_and_answers() {
    let dir = Path::new("repo");
    let staged = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t", "--recurse-submodules"][..];
    let retry = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-s", "-t"][..];
    let other = &["-c", "diff.autoRefreshIndex=false", "ls-files", "-z", "-o", "--exclude-standard"][..];
    let ok = |text: &str| GitReply::Ok(text.as_bytes().to_vec());
    let empty = WorkingCopyFiles::default();
    for (replies, args, probes, expected) in [
        (vec![ok("H 160000 abcd 0\tmodule\0"), ok("")], vec![staged, other], vec![],
            Ok(WorkingCopyFiles { nested: vec!["module".into()], ..empty.clone() })),
        (vec![ok("S 160000 abcd 0\tvendor/lib\0"), ok("")], vec![staged, other], vec![],
            Ok(WorkingCopyFiles { nested: vec!["vendor/lib".into()], ..empty.clone() })),
        (vec![ok("H 100644 abcd 0\tfile\0"), ok("")], vec![staged, other], vec![],
            Ok(WorkingCopyFiles { tracked: vec!["file".into()], ..empty.clone() })),
        (vec![ok("S 100644 abcd 0\tmissing\0"), ok("")], vec![staged, other],
            vec![Exists(dir.join("missing"))], Ok(empty.clone())),
        (vec![ok("S 100644 abcd 0\tkept\0"), ok("")], vec![staged, other], vec![Exists(dir.join("kept"))],
            Ok(WorkingCopyFiles { tracked: vec!["kept".into()], ..empty.clone() })),
        (vec![ok(""), ok("z\0\0a/\0")], vec![staged, other], vec![],
            Ok(WorkingCopyFiles { untracked: vec!["z".into(), "a/".into()], ..empty })),
        (vec![outside(), GitReply::Unavailable], vec![staged, retry], vec![], Err(VcsError::Unavailable)),
        (vec![ok("H 100644 abcd 0\tfile\0"), outside()], vec![staged, other], vec![], Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(replies);
        let files = ScriptedGitFiles::new(vec![(dir.join("kept"), ScriptedPath::File(vec![]))], None);
        assert_eq!(git_files(&run, &files, Hook, dir), expected);
        check(&run, &args, GitLimit::Bounded);
        assert_eq!(files.asked(), probes);
    }
}
