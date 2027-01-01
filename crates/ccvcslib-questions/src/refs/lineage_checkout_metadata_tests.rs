// codechi:test zut
use super::git_lineage_tests::{Path, Revision, VcsError, A, B};
use super::lineage_checkout_metadata;

const ZERO: &str = "0000000000000000000000000000000000000000";

#[test]
fn reads_this_copys_record() {
    let listing = |record: &str| format!("worktree /main\0HEAD {A}\0branch refs/heads/main\0\0{record}\0\0");
    let here = |attributes: &str| listing(&format!("worktree /w\0{attributes}"));
    let on = |branch: Option<&str>, id: Option<&str>| (branch.map(String::from), id.map(|id| Revision(id.into())));
    let (zero64, b64) = ("0".repeat(64), "b".repeat(64));
    for (attributes, expected) in [
        (format!("HEAD {B}\0branch refs/heads/zone/x"), on(Some("zone/x"), Some(B))),
        (format!("HEAD {b64}\0branch refs/heads/topic\0locked moving"), on(Some("topic"), Some(b64.as_str()))),
        (format!("HEAD {B}\0detached"), on(None, Some(B))),
        (format!("HEAD {ZERO}\0branch refs/heads/topic"), on(Some("topic"), None)),
        (format!("HEAD {zero64}\0branch refs/heads/topic"), on(Some("topic"), None)),
    ] {
        let output = here(&attributes);
        assert_eq!(lineage_checkout_metadata(Path::new("/w"), output.as_bytes(), || Ok(None)), Ok(expected), "{output:?}");
    }
    let first = here(&format!("HEAD {B}\0detached"));
    assert_eq!(lineage_checkout_metadata(Path::new("/main"), first.as_bytes(), || Ok(None)),
        Ok(on(Some("main"), Some(A))));
    for output in [
        String::new(),
        format!("worktree /w\0HEAD {B}\0detached\0"),
        format!("worktree /other\0HEAD {B}\0detached\0\0"),
        format!("HEAD {B}\0detached\0\0"),
        listing(&format!("worktree /w\0HEAD {B}\0detached\0\0worktree /w\0HEAD {B}\0detached")),
        listing("worktree /w\0bare"),
        here(&format!("HEAD {ZERO}")),
        here("detached"),
        here(&format!("HEAD {B}\0HEAD {A}\0detached")),
        here(&format!("HEAD {B}\0branch refs/heads/topic\0detached")),
        here("HEAD not-an-id\0detached"),
        here("HEAD abcd\0detached"),
        here("HEAD 0000\0branch refs/heads/topic"),
        here(&format!("HEAD {ZERO}\0detached")),
        here(&format!("HEAD {B}\0branch refs/other/x")),
        here(&format!("HEAD {B}\0branch refs/heads/")),
    ] {
        let answer = lineage_checkout_metadata(Path::new("/w"), output.as_bytes(), || Ok(None));
        assert!(matches!(answer, Err(VcsError::Failed(_))), "{output:?}: {answer:?}");
    }
}

#[cfg(unix)]
#[test]
fn matches_the_paths_own_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let root = Path::new(std::ffi::OsStr::from_bytes(b"/w \n\xff"));
    let output = [&b"worktree /w \n\xff\0HEAD "[..], B.as_bytes(), b"\0detached\0\0"].concat();
    assert_eq!(lineage_checkout_metadata(root, &output, || Ok(None)), Ok((None, Some(Revision(B.into())))));
}

#[cfg(windows)]
#[test]
fn matches_either_separator_and_drive_case() {
    let output = format!("worktree c:/code/w\0HEAD {B}\0detached\0\0");
    let answer = lineage_checkout_metadata(Path::new(r"C:\code\w"), output.as_bytes(), || Ok(None));
    assert_eq!(answer, Ok((None, Some(Revision(B.into())))));
}
