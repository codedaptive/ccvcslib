// codechi:test zut
use crate::star_run::star_run;

/// A labelled case: the pattern, the index of the run's first `*`, and the expected (end, crosses folders).
type Row = (&'static str, &'static [u8], usize, (usize, bool));

#[test]
fn star_run_ends_the_run_and_says_whether_it_crosses_folders() {
    let rows: &[Row] = &[
        ("lone star at the end", b"*", 0, (1, false)),
        ("double star alone", b"**", 0, (2, true)),
        ("leading double star before a slash", b"**/foo", 0, (2, true)),
        ("double star between slashes", b"a/**/b", 2, (4, true)),
        ("trailing double star after a slash", b"a/**", 2, (4, true)),
        ("triple star counts as double", b"***/a", 0, (3, true)),
        ("double star before an escaped slash", b"**\\/a", 0, (2, true)),
        ("double star after a name part", b"a**/b", 1, (3, false)),
        ("double star before a name part", b"**a", 0, (2, false)),
        ("single star between slashes", b"a/*/b", 2, (3, false)),
        ("run starting mid-run is shorter", b"a/**", 3, (4, false)),
    ];
    for (label, glob, first, expected) in rows {
        assert_eq!(star_run(glob, *first), *expected, "{label}");
    }
}
