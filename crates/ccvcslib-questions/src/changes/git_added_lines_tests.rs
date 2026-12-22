// codechi:test zut
use super::git_added_lines;
use super::staged_listing_tests::{check, outside, script};
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError, Revision, AddedLines, LineRange};
use ccvcslib_run_api::{GitLimit, GitReply};
use std::path::Path;

#[test]
fn added_lines_requests_and_answers() {
    let run = script(vec![]);
    assert_eq!(git_added_lines(&run, Hook, Path::new("repo"), &Revision("HEAD".into()), &["-p".into(), "x".into()]),
        Err(VcsError::Failed("not a revision id".into())));
    assert!(run.asked().is_empty());
    for base in ["", "abc", "HEAD", "--all", "main~1", &"a".repeat(65)] {
        let run = script(vec![]);
        assert_eq!(git_added_lines(&run, Hook, Path::new("repo"), &Revision(base.into()), &["file.txt".into()]),
            Err(VcsError::Failed("not a revision id".into())));
        assert!(run.asked().is_empty());
    }
    for (reply, expected) in [
        (GitReply::Ok(b"+++ x\n@@ -0,0 +1 @@\n+line\n".to_vec()), Ok(vec![AddedLines {
            path: "x".into(), lines: vec![LineRange { start: 1, end: 2 }],
        }])),
        (outside(), Err(VcsError::NotAWorkingCopy)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_added_lines(&run, Hook, Path::new("repo"), &Revision("abcd".into()), &["-p".into(), "x".into()]), expected);
        check(&run, &[&["-c", "diff.autoRefreshIndex=false", "diff", "-U0", "--no-color", "--no-renames", "--no-ext-diff",
            "--no-prefix", "--no-relative", "--no-textconv", "abcd", "--", "-p", "x"]], GitLimit::Bounded);
    }
}
