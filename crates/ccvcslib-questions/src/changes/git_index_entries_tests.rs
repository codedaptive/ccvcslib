// codechi:test zut
use super::git_index_entries;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, IndexEntry, RevisionEntryKind, Revision};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn index_entries_requests_and_answers() {
    for (reply, expected) in [
        (GitReply::Ok(b"100755 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 2\tf\0".to_vec()), Ok(vec![IndexEntry {
            path: "f".into(), kind: RevisionEntryKind::ExecutableFile, stage: 2,
            id: Revision("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
        }])),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_index_entries(&run, Hook, Path::new("repo")), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "ls-files", "-s", "-z", "--full-name", "--", ":/"]], GitLimit::Bounded);
    }
}
