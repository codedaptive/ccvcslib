// codechi:test zut
use super::git_lineage_checked_out;
use super::git_lineage_tests::*;

#[test]
fn reads_checkout() {
    for dir in ["missing", "file"] {
        let run = script(vec![]);
        assert_eq!(git_lineage_checked_out(&run, &files(), Hook, Path::new(dir)), Err(VcsError::NotAWorkingCopy));
        reads(&run, &[]);
    }
    let dir = Path::new("w");
    let bare = "fatal: this operation must be run in a work tree";
    for (reply, expected) in [
        (exit(128, "fatal: not a git repository"), Ok(None)),
        (exit(128, "fatal: gitfile does not point to a valid repository"), Ok(None)),
        (exit(128, bare), Err(VcsError::Failed(VcsFailure::new(bare, Some(128))))),
        (ok("\n"), Err(VcsError::Failed("empty answer".into()))),
        (GitReply::Unavailable, Err(VcsError::Unavailable)),
    ] {
        let run = script(vec![reply]);
        assert_eq!(git_lineage_checked_out(&run, &files(), Hook, dir), expected);
        reads(&run, &[TOPLEVEL]);
    }
    for (reply, expected) in [
        (unborn("topic"), Ok(Some((Some("topic".into()), None)))),
        (detached(), Ok(Some((None, Some(Revision(A.into())))))),
        (ok(&format!("worktree w\0HEAD {A}\0branch refs/tags/x\0\0")),
            Err(VcsError::Failed("HEAD names no branch git status can show".into()))),
        (exit(129, "unknown switch"), Err(VcsError::Failed(VcsFailure::new("unknown switch", Some(129))))),
        (GitReply::NotAWorkingCopy, Ok(None)),
        (exit(128, "fatal: not a git repository"), Ok(None)),
    ] {
        let run = script(vec![ok("w\n"), reply]);
        assert_eq!(git_lineage_checked_out(&run, &files(), Hook, dir), expected);
        reads(&run, &[TOPLEVEL, WORKTREES]);
    }
}

#[cfg(unix)]
#[test]
fn matches_raw_toplevel_after_stripping_one_lf() {
    let listing = [&b"worktree /w\xff \r\n\0HEAD "[..], B.as_bytes(), b"\0detached\0\0"].concat();
    let run = script(vec![GitReply::Ok(b"/w\xff \r\n\n".to_vec()), GitReply::Ok(listing)]);
    assert_eq!(git_lineage_checked_out(&run, &files(), Hook, Path::new("w")), Ok(Some((None, Some(Revision(B.into()))))));
    reads(&run, &[TOPLEVEL, WORKTREES]);
}

#[test]
fn matches_a_git_directory_only_for_the_main_checkout() {
    let own = &["rev-parse", "--absolute-git-dir"][..];
    let common = &["rev-parse", "--path-format=absolute", "--git-common-dir"][..];
    let dir = Path::new("w");
    for (root, storage) in [("/repo/sub", "/repo/.git/modules/sub"), ("/copy", "/separate\nstore")] {
        let path = format!("{storage}\n");
        let run = script(vec![ok(&format!("{root}\n")), head(storage), ok(&path), ok(&path)]);
        assert_eq!(git_lineage_checked_out(&run, &files(), Hook, dir),
            Ok(Some((Some("topic".into()), Some(Revision(B.into()))))));
        reads(&run, &[TOPLEVEL, WORKTREES, own, common]);
    }
    for listing in [head("/main"), ok("worktree /other\0bare\0"), ok("worktree \0bare\0\0")] {
        let run = script(vec![ok("/copy\n"), listing]);
        assert!(matches!(git_lineage_checked_out(&run, &files(), Hook, dir), Err(VcsError::Failed(_))));
        reads(&run, &[TOPLEVEL, WORKTREES]);
    }
    let run = script(vec![ok("/copy\n"), head("/store"), GitReply::NotAWorkingCopy]);
    assert_eq!(git_lineage_checked_out(&run, &files(), Hook, dir), Ok(None));
    reads(&run, &[TOPLEVEL, WORKTREES, own]);
    let run = script(vec![ok("/copy\n"), head("/store"), ok("/store\n"), GitReply::NotAWorkingCopy]);
    assert_eq!(git_lineage_checked_out(&run, &files(), Hook, dir), Ok(None));
    reads(&run, &[TOPLEVEL, WORKTREES, own, common]);
    for (git_dir, common_dir) in [("/main/worktrees/w", "/main"), ("/absent", "/absent")] {
        let run = script(vec![ok("/copy\n"), head("/main/worktrees/w"), ok(git_dir), ok(common_dir)]);
        assert!(matches!(git_lineage_checked_out(&run, &files(), Hook, dir), Err(VcsError::Failed(_))));
        reads(&run, &[TOPLEVEL, WORKTREES, own, common]);
    }
}

#[test]
fn reads_one_pair_per_linked_checkout_even_when_head_switches_back() {
    let switched = ok(&format!("worktree /main\0HEAD {B}\0branch refs/heads/main\0\0\
        worktree /linked\0HEAD {A}\0branch refs/heads/other\0\0"));
    let run = script(vec![ok("/linked\n"), head("/linked"), ok("/linked\n"), switched,
        ok("/linked\n"), head("/linked")]);
    for (branch, id) in [("topic", B), ("other", A), ("topic", B)] {
        assert_eq!(git_lineage_checked_out(&run, &files(), Hook, Path::new("w")),
            Ok(Some((Some(branch.into()), Some(Revision(id.into()))))));
    }
    reads(&run, &[TOPLEVEL, WORKTREES, TOPLEVEL, WORKTREES, TOPLEVEL, WORKTREES]);
}
