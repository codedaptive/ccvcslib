// codechi:test zut
//! Literal exclude pathspecs and their refusals.

use super::exclude_pathspec::exclude_pathspec;
use ccvcslib_data::{Exclude, VcsError};

#[test]
fn exclude_pathspec_refuses_unusable_paths() {
    for path in ["", "a//b", ".", "..", "a/./b", "a/../b", "/a", "a/", "a\0b"] {
        for exclude in [Exclude::Folder(path.into()), Exclude::Path(path.into())] {
            let answer = exclude_pathspec(&exclude);
            let Err(VcsError::Failed(failure)) = &answer else { panic!("{exclude:?}: {answer:?}") };
            assert_eq!(failure.exit_status, None, "{exclude:?}");
            assert_eq!(failure.message, format!("not a usable exclude: {path:?}"), "{exclude:?}");
        }
    }
}

#[cfg(windows)]
#[test]
fn exclude_pathspec_refuses_a_backslash_on_windows() {
    for path in [r"w\z", r"\x"] {
        for exclude in [Exclude::Folder(path.into()), Exclude::Path(path.into())] {
            let answer = exclude_pathspec(&exclude);
            let Err(VcsError::Failed(failure)) = &answer else { panic!("{exclude:?}: {answer:?}") };
            assert_eq!(failure.exit_status, None, "{exclude:?}");
            assert_eq!(failure.message, format!("not a usable exclude: {path:?}"), "{exclude:?}");
        }
    }
}

#[test]
fn exclude_pathspec_forms_literal_patterns() {
    let rows = [
        (Exclude::Folder("target".into()), r":(exclude,glob)**/target/**"),
        (Exclude::Folder("a*b".into()), r":(exclude,glob)**/a[*]b/**"),
        (Exclude::Folder("q?".into()), r":(exclude,glob)**/q[?]/**"),
        (Exclude::Folder("b[1]".into()), r":(exclude,glob)**/b[[]1]/**"),
        (Exclude::Folder("big]".into()), r":(exclude,glob)**/big]/**"),
        (Exclude::Folder("-out".into()), r":(exclude,glob)**/-out/**"),
        (Exclude::Folder("build/out".into()), r":(exclude,glob)**/build/out/**"),
        (Exclude::Path("big.bin".into()), r":(exclude,glob)[b]ig.bin"),
        (Exclude::Path("!x".into()), r":(exclude,glob)![x]"),
        (Exclude::Path("^x".into()), r":(exclude,glob)^[x]"),
        (Exclude::Path("]x".into()), r":(exclude,glob)[]]x"),
        (Exclude::Path("big]".into()), r":(exclude,glob)[b]ig]"),
        (Exclude::Path("*x".into()), r":(exclude,glob)[*]x"),
        (Exclude::Path("?x".into()), r":(exclude,glob)[?]x"),
        (Exclude::Path("[x".into()), r":(exclude,glob)[[]x"),
        (Exclude::Path("a*b".into()), r":(exclude,glob)[a][*]b"),
        (Exclude::Path("d/x[1].txt".into()), r":(exclude,glob)[d]/x[[]1].txt"),
        (Exclude::Path("-big.bin".into()), r":(exclude,glob)[-]big.bin"),
        (Exclude::Path("é.txt".into()), r":(exclude,glob)[é].txt"),
        (Exclude::Path("!^/!".into()), r":(exclude,glob)!^/!"),
        (Exclude::Path("!/x".into()), r":(exclude,glob)!/[x]"),
    ];
    #[cfg(not(windows))]
    let rows = rows.into_iter().chain([
        (Exclude::Folder(r"w\z".into()), r":(exclude,glob)**/w[\\]z/**"),
        (Exclude::Path(r"\x".into()), r":(exclude,glob)[\\]x"),
        (Exclude::Path(r"back\slash".into()), r":(exclude,glob)[b]ack[\\]slash"),
    ]);
    for (exclude, expected) in rows {
        assert_eq!(exclude_pathspec(&exclude), Ok(expected.into()), "{exclude:?}");
    }
}
