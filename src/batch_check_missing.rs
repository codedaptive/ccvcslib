//! `batch_check_missing`: the ids `git cat-file --batch-check` reports missing, for question 63's prefetch.

/// The id of each line `<id> missing` of `stdout`, in order; any other line (`<id> <type> <size>` for an object the
/// store holds) is ignored.
pub(crate) fn batch_check_missing(stdout: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stdout).lines().filter_map(|line| line.strip_suffix(" missing")).map(String::from).collect()
}
