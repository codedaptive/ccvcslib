// codechi:test zut
use super::read_move_refusal::read_move_refusal;

#[test]
fn read_move_refusal_reads_the_path_git_names() {
    let graft_hint = "hint: Support for <GIT_DIR>/info/grafts is deprecated\nhint: and will be removed in a future Git version.\nhint:\n";
    for (case, stderr, expected) in [
        ("not uptodate", "error: Entry 'd/changed' not uptodate. Cannot merge.\n".to_string(), Some("d/changed")),
        (
            "entry overwritten",
            "error: Entry 'd/deleted' would be overwritten by merge. Cannot merge.\n".to_string(),
            Some("d/deleted"),
        ),
        (
            "untracked overwritten",
            "error: Untracked working tree file 'd/added' would be overwritten by merge.\n".to_string(),
            Some("d/added"),
        ),
        (
            "untracked removed",
            "error: Untracked working tree file 'd/gone' would be removed by merge.\n".to_string(),
            Some("d/gone"),
        ),
        (
            "untracked removed holding a quote",
            "error: Untracked working tree file 'it's' would be removed by merge.\n".to_string(),
            Some("it's"),
        ),
        ("path holding a quote", "error: Entry 'it's' not uptodate. Cannot merge.\n".to_string(), Some("it's")),
        (
            "after a graft hint",
            format!("{graft_hint}error: Entry 'other' would be overwritten by merge. Cannot merge.\n"),
            Some("other"),
        ),
        ("unknown stderr", "fatal: failed to unpack tree object abc\n".to_string(), None),
    ] {
        assert_eq!(read_move_refusal(&stderr).as_deref(), expected, "{case}");
    }
}
