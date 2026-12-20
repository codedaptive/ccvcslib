// codechi:test zut
use crate::parse_partial_paths::parse_partial_paths;
use ccvcslib_data::VcsError;
use std::path::PathBuf;

/// One case: its name, the cone-mode list, the raw patterns, and the answer expected.
type Row = (&'static str, &'static str, &'static str, Result<Vec<PathBuf>, VcsError>);

fn paths(items: &[&str]) -> Vec<PathBuf> {
    items.iter().map(PathBuf::from).collect()
}

#[test]
fn parse_partial_paths_reads_cone_folders_and_refuses_raw_patterns() {
    let cone_patterns = "/*\n!/*/\n/d1/\n!/d1/*/\n/d1/x/\n/d 2/\n";
    let rows: Vec<Row> = vec![
        ("folders", "d 2\nd1/x\n", cone_patterns, Ok(paths(&["d 2", "d1/x"]))),
        ("a quoted folder", "d1\n\"d\\303\\251\"\n\"ta\\tb\"\n", cone_patterns, Ok(paths(&["d1", "dé", "ta\tb"]))),
        ("an empty cone", "", "/*\n!/*/\n", Ok(Vec::new())),
        ("an empty pattern file", "", "", Ok(Vec::new())),
        ("non-cone patterns", "/d2/\n!/d2/x\n", "/d2/\n!/d2/x\n", Err(VcsError::Failed("not cone mode".into()))),
        ("a plain non-cone pattern", "d2\n", "d2\n", Err(VcsError::Failed("not cone mode".into()))),
        ("a bad quote", "d1\n\"ta\\qb\"\n", cone_patterns, Err(VcsError::Failed("badly quoted path".into()))),
    ];
    for (case, cone, patterns, expected) in rows {
        assert_eq!(parse_partial_paths(cone.as_bytes(), patterns.as_bytes()), expected, "{case}");
    }
}
