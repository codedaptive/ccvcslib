//! Literal exclude pathspecs and their refusals.

use super::exclude_pathspec::exclude_pathspec;
use super::{Exclude, VcsError};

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

#[test]
fn exclude_pathspec_forms_literal_patterns() {
    for (exclude, expected) in [
        (Exclude::Folder("target".into()), r":(exclude,glob)**/target/**"),
        (Exclude::Folder("-out".into()), r":(exclude,glob)**/-out/**"),
        (Exclude::Path("-big.bin".into()), r":(exclude,glob)\-big.bin"),
        (Exclude::Folder("build/out".into()), r":(exclude,glob)**/build/out/**"),
        (Exclude::Folder("a*b".into()), r":(exclude,glob)**/a\*b/**"),
        (Exclude::Path("big.bin".into()), r":(exclude,glob)\big.bin"),
        (Exclude::Path("d/x[1].txt".into()), r":(exclude,glob)\d/x\[1].txt"),
        (Exclude::Path("*x".into()), r":(exclude,glob)\*x"),
        (Exclude::Path("back\\slash".into()), r":(exclude,glob)\back\\slash"),
        (Exclude::Path("q?".into()), r":(exclude,glob)\q\?"),
    ] {
        assert_eq!(exclude_pathspec(&exclude), Ok(expected.into()), "{exclude:?}");
    }
}
