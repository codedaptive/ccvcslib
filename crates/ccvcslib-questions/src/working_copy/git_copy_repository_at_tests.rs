// codechi:test zut
use super::git_copy_repository_at;
use super::git_make_working_copy_at_tests::{copy_cases, COPY};

#[test]
fn independent_copy() {
    copy_cases(git_copy_repository_at, &[
        "-c", "protocol.file.allow=always", "clone", "--quiet", "--no-checkout", "--no-hardlinks", "--", "/repo", COPY,
    ]);
}
