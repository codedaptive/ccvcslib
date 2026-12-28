// codechi:test zut
use crate::parse_staged_entries;
use std::path::PathBuf;

#[test]
fn unit_a_preserves_paths_and_entry_order() {
    assert_eq!(
        parse_staged_entries(b"H 100644 abc 0\tsrc/a b.rs\0H 100755 fed 0\tcaf\xc3\xa9\tfile\0"),
        Ok(vec![
            (PathBuf::from("src/a b.rs"), false, false),
            (PathBuf::from("café\tfile"), false, false),
        ])
    );
}

#[cfg(unix)]
#[test]
fn staged_entries_keep_non_utf8_bytes() {
    let entries = parse_staged_entries(b"H 100644 abc 0\tcaf\xe9\0H 100644 def 0\tcaf\xff\0").unwrap();
    assert_eq!(
        entries.iter().map(|(path, _, _)| path.as_os_str().as_encoded_bytes()).collect::<Vec<_>>(),
        [b"caf\xe9".as_slice(), b"caf\xff"]
    );
}

#[cfg(not(unix))]
#[test]
fn one_non_utf8_name_fails_the_staged_listing() {
    assert_eq!(
        parse_staged_entries(b"H 100644 abc 0\tvalid\0H 100644 def 0\tcaf\xe9\0"),
        Err(ccvcslib_data::VcsError::Failed("path is not valid UTF-8: caf\\xe9".into()))
    );
}

#[test]
fn unit_a_skips_entries_without_tabs() {
    assert_eq!(
        parse_staged_entries(b"\0invalid\0H 100644 abc 0\tvalid\0also invalid\0\0"),
        Ok(vec![(PathBuf::from("valid"), false, false)])
    );
}

#[test]
fn unit_a_marks_s_but_not_h_as_skip_worktree() {
    assert_eq!(
        parse_staged_entries(b"S 100644 abc 0\tgone.txt\0H 100644 def 0\tpresent.txt\0"),
        Ok(vec![
            (PathBuf::from("gone.txt"), false, true),
            (PathBuf::from("present.txt"), false, false),
        ])
    );
}

#[test]
fn unit_a_detects_gitlink_mode_after_tag() {
    assert_eq!(
        parse_staged_entries(b"H 160000 def 0\tmodules/lib\0"),
        Ok(vec![(PathBuf::from("modules/lib"), true, false)])
    );
}

#[test]
fn unit_a_marks_skip_worktree_gitlink_with_both_flags() {
    assert_eq!(
        parse_staged_entries(b"S 160000 def 0\tmodules/lib\0"),
        Ok(vec![(PathBuf::from("modules/lib"), true, true)])
    );
}

#[test]
fn unit_a_other_tags_are_not_skip_worktree() {
    assert_eq!(
        parse_staged_entries(
            b"M 100644 abc 0\tm\0R 100644 abc 0\tr\0C 100644 abc 0\tc\0K 100644 abc 0\tk\0? 100644 abc 0\tunknown\0"
        ),
        Ok(vec![
            (PathBuf::from("m"), false, false),
            (PathBuf::from("r"), false, false),
            (PathBuf::from("c"), false, false),
            (PathBuf::from("k"), false, false),
            (PathBuf::from("unknown"), false, false),
        ])
    );
}
