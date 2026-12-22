// codechi:test zut
use crate::ignore_pattern::IgnorePattern;
use crate::ignore_verdict::ignore_verdict;

fn pattern(glob: &[u8], negated: bool, anchored: bool, folder_only: bool) -> IgnorePattern {
    IgnorePattern { glob: glob.to_vec(), negated, anchored, folder_only }
}

/// A label, the patterns, the path, whether it is a folder, and the verdict git gives.
type Row = (&'static str, Vec<IgnorePattern>, &'static [u8], bool, Option<bool>);

#[test]
fn ignore_verdict_takes_the_last_matching_pattern() {
    let objects = pattern(b"*.o", false, false, false);
    let keep = pattern(b"keep.o", true, false, false);
    let rows: Vec<Row> = vec![
        ("no patterns", vec![], b"a", false, None),
        ("unanchored at the top", vec![objects.clone()], b"y.o", false, Some(true)),
        ("unanchored at any depth", vec![objects.clone()], b"x/z/y.o", false, Some(true)),
        ("unanchored miss", vec![objects.clone()], b"x/y.c", false, None),
        ("unanchored matches the last part only", vec![pattern(b"x", false, false, false)], b"x/y", false, None),
        ("anchored match", vec![pattern(b"a/b", false, true, false)], b"a/b", false, Some(true)),
        ("anchored not deeper", vec![pattern(b"a/b", false, true, false)], b"x/a/b", false, None),
        ("leading slash, top", vec![pattern(b"b", false, true, false)], b"b", false, Some(true)),
        ("leading slash, not deeper", vec![pattern(b"b", false, true, false)], b"x/b", false, None),
        ("folders only, a file", vec![pattern(b"build", false, false, true)], b"build", false, None),
        ("folders only, a folder", vec![pattern(b"build", false, false, true)], b"build", true, Some(true)),
        ("folders only, deep folder", vec![pattern(b"build", false, false, true)], b"x/build", true, Some(true)),
        ("later negation re-includes", vec![objects.clone(), keep.clone()], b"keep.o", false, Some(false)),
        ("later negation leaves others", vec![objects.clone(), keep.clone()], b"x.o", false, Some(true)),
        ("later plain pattern wins", vec![keep.clone(), objects.clone()], b"keep.o", false, Some(true)),
        ("case is exact", vec![pattern(b"A", false, false, false)], b"a", false, None),
        ("trailing starstar inside", vec![pattern(b"a/**", false, true, false)], b"a/x/y", false, Some(true)),
        ("non-UTF-8 name", vec![pattern(b"\xff", false, false, false)], b"d/\xff", false, Some(true)),
    ];
    for (label, patterns, path, is_folder, expected) in rows {
        assert_eq!(ignore_verdict(&patterns, path, is_folder), expected, "{label}");
    }
}
