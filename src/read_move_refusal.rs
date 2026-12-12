//! `read_move_refusal`: the path git names when `read-tree -m -u`, or its dry run, refuses to move a working copy.

const SHAPES: [(&str, &str); 4] = [
    ("error: Entry '", "' not uptodate. Cannot merge."),
    ("error: Entry '", "' would be overwritten by merge. Cannot merge."),
    ("error: Untracked working tree file '", "' would be overwritten by merge."),
    ("error: Untracked working tree file '", "' would be removed by merge."),
];

/// The path in the first line of `stderr` that has one of the refusal shapes, None when no line has one. Other lines
/// (git's hints among them) are skipped. The path is everything between the known prefix and the known suffix, so
/// a path holding `'` is read whole; git prints it unquoted.
pub(crate) fn read_move_refusal(stderr: &str) -> Option<String> {
    stderr.lines().find_map(|line| {
        SHAPES.iter().find_map(|(prefix, suffix)| line.strip_prefix(prefix)?.strip_suffix(suffix).map(String::from))
    })
}
