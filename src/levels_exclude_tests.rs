// codechi:test zut
use crate::ignore_level::IgnoreLevel;
use crate::levels_exclude::levels_exclude;
use crate::parse_ignore_file::parse_ignore_file;

type Case<'a> = (&'a str, &'a [(usize, &'a [u8])], &'a [u8], bool, bool);

#[test]
fn levels_exclude_applies_the_deepest_verdict() {
    let cases: &[Case] = &[
        ("deeper re-includes", &[(0, b"*.o\n"), (4, b"!keep.o\n")], b"sub/keep.o", false, false),
        ("shallower applies", &[(0, b"*.o\n"), (4, b"other\n")], b"sub/file.o", false, true),
        ("folder pattern on file", &[(0, b"build/\n")], b"build", false, false),
        ("folder pattern on folder", &[(0, b"build/\n")], b"build", true, true),
        ("no verdict", &[(0, b"*.o\n"), (4, b"other\n")], b"sub/file.txt", false, false),
        ("anchored in subfolder", &[(0, b"other\n"), (4, b"/build/\n")], b"sub/build", true, true),
        ("anchored not deeper", &[(0, b"other\n"), (4, b"/build/\n")], b"sub/x/build", true, false),
    ];
    for (label, rules, rel, folder, expected) in cases {
        let levels: Vec<IgnoreLevel> = rules.iter().map(|(start, bytes)| (*start, parse_ignore_file(bytes))).collect();
        assert_eq!(levels_exclude(&levels, rel, *folder), *expected, "{label}");
    }
}
