pub(crate) fn stderr_means_no_working_copy(stderr: &str) -> bool {
    let stderr = stderr.to_lowercase();
    stderr.contains("not a git repository") || stderr.contains("gitfile does not point to a valid repository")
}
