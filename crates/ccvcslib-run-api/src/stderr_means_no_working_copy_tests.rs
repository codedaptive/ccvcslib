// codechi:test zut
use crate::stderr_means_no_working_copy::stderr_means_no_working_copy;

#[test]
fn stderr_means_no_working_copy_matches_both_diagnostics_case_insensitively() {
    for (stderr, expected) in [
        ("fatal: not a git repository (or any of the parent directories): .git", true),
        ("fatal: NOT A GIT REPOSITORY", true),
        ("fatal: gitfile does not point to a valid repository: C:/x/.git", true),
        ("FATAL: GITFILE DOES NOT POINT TO A VALID REPOSITORY: C:/x/.git", true),
        ("fatal: bad object", false),
        ("", false),
        ("fatal: 'origin' does not appear to be a git repository", false),
    ] {
        assert_eq!(stderr_means_no_working_copy(stderr), expected, "{stderr:?}");
    }
}
