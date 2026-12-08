//! `star_run`: where a run of `*` in a wildmatch pattern ends, and whether it is a `**` that crosses folders.

/// For the run of `*` starting at `glob[first]`: the index just past the run, and whether the run matches across
/// folders. It does when it has two or more `*`, sits at the pattern's start or right after a `/`, and is followed by
/// the pattern's end, a `/` or an escaped `\/`; any other run matches within one folder only.
pub(crate) fn star_run(glob: &[u8], first: usize) -> (usize, bool) {
    let end = first + glob[first..].iter().take_while(|&&b| b == b'*').count();
    let after_slash = first == 0 || glob[first - 1] == b'/';
    let before_slash = matches!(glob.get(end), None | Some(b'/')) || glob[end..].starts_with(b"\\/");
    (end, end - first >= 2 && after_slash && before_slash)
}
