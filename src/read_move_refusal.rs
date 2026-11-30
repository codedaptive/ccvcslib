//! `read_move_refusal`: the path git names when `read-tree -m -u`, or its dry run, refuses to move a working copy.

/// The line shapes of `read-tree -m -u <from> <to>`'s refusal that name a path in the way, as prefix and suffix
/// around the path (git 2.56, `LC_ALL=C`, which `git_env_sets` gives every git call): a tracked file changed against the index, an index
/// entry that differs from `from`, and an untracked file at a path the move writes.
const SHAPES: [(&str, &str); 3] = [
    ("error: Entry '", "' not uptodate. Cannot merge."),
    ("error: Entry '", "' would be overwritten by merge. Cannot merge."),
    ("error: Untracked working tree file '", "' would be overwritten by merge."),
];

/// The path in the first line of `stderr` that has one of the refusal shapes, None when no line has one. Other lines
/// (git's hints among them) are skipped. The path is everything between the known prefix and the known suffix, so
/// a path holding `'` is read whole; git prints it unquoted.
pub(crate) fn read_move_refusal(stderr: &str) -> Option<String> {
    stderr.lines().find_map(|line| {
        SHAPES.iter().find_map(|(prefix, suffix)| line.strip_prefix(prefix)?.strip_suffix(suffix).map(String::from))
    })
}
