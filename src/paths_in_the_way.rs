//! `paths_in_the_way`: every path that stops a working copy moving from one tree to another.

/// The paths the move changes (`changed`) that also differ locally, in the index (`staged`) or in the files
/// (`worktree`); then `named`, the path git's own refusal names, so the answer is never empty. Sorted, no repeats.
/// `changed` and `staged` are NUL-separated paths; `worktree` is NUL-separated `ls-files -t` entries, `<tag> <path>`.
/// A path tagged `R` (deleted from disk) is left out even when it also comes tagged `C`: `read-tree -m -u` does not
/// refuse to move over a file deleted locally. Every list is read as lossy UTF-8.
pub(crate) fn paths_in_the_way(changed: &[u8], staged: &[u8], worktree: &[u8], named: &str) -> Vec<String> {
    let entries = |list: &[u8]| -> Vec<String> {
        list.split(|&byte| byte == 0)
            .filter(|entry| !entry.is_empty())
            .map(|entry| String::from_utf8_lossy(entry).into_owned())
            .collect()
    };
    let tagged = entries(worktree);
    let removed: Vec<_> = tagged.iter().filter_map(|entry| entry.strip_prefix("R ")).collect();
    let mut local = entries(staged);
    local.extend(tagged.iter().filter_map(|entry| entry.get(2..)).filter(|path| !removed.contains(path)).map(String::from));
    let mut paths: Vec<String> =
        entries(changed).into_iter().filter(|path| local.contains(path)).chain([named.to_string()]).collect();
    paths.sort();
    paths.dedup();
    paths
}
